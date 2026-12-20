use std::{env, time::Duration};

use axum::{
    Router, ServiceExt,
    body::Body,
    extract, http,
    routing::{delete, get, patch, post},
};
use tower::Layer;
use tower_http::{normalize_path::NormalizePathLayer, trace::TraceLayer};
use tower_request_id::{RequestId, RequestIdLayer};
use tracing::Span;

use crate::{
    handlers,
    listener::setup_listeners,
    logging::{LogBodies, RX_PREFIX, TX_PREFIX, setup_logging},
    middleware::{BodyLimit, limit_request_body_size, log_request_response},
    settings::Settings,
    shutdown::{setup_shutdown, wait_shutdown},
    state::AppState,
};

pub(crate) async fn setup_server() {
    // Settings
    let config_path = env::args().nth(1);
    let settings = Settings::new(config_path);

    // Logging
    let (_log_guard, log_bodies) = setup_logging(settings.log);

    // Shared state
    let state = AppState::new(
        settings.app.standard_threads,
        settings.app.heavy_threads,
        settings.cache.dir,
    );

    // Cleanup task
    let state_cleanup = state.clone();
    tokio::spawn(async move {
        state_cleanup
            .get_refine()
            .setup_periodic_cleanup(
                Duration::from_secs(settings.app.sol_cleanup_interval),
                Duration::from_secs(settings.app.sol_lifetime),
            )
            .await
    });

    // HTTP routing
    let router = Router::new()
        .route("/", get(handlers::root))
        // Data source handlers
        .route("/src/{alias}", post(handlers::add_src))
        .route("/src/{alias}", get(handlers::get_src))
        .route("/src/{alias}", delete(handlers::remove_src))
        .route("/src/{alias}/single", post(handlers::query_src))
        .route("/src/{alias}/batch", post(handlers::batch_src))
        // Solar system handlers
        .route("/sol", post(handlers::add_sol))
        .route("/sol/{sol_id}", get(handlers::get_sol))
        .route("/sol/{sol_id}", patch(handlers::change_sol))
        .route("/sol/{sol_id}", delete(handlers::remove_sol))
        .route("/sol/{sol_id}/src", patch(handlers::switch_sol_src))
        .route("/sol/{sol_id}/stats", post(handlers::get_sol_stats))
        .route("/sol/{sol_id}/validate", post(handlers::validate_sol))
        .route("/sol/{sol_id}/batch", post(handlers::batch_sol))
        // Fleet handlers
        .route("/sol/{sol_id}/fleet", post(handlers::add_fleet))
        .route("/sol/{sol_id}/fleet/{fleet_id}", get(handlers::get_fleet))
        .route("/sol/{sol_id}/fleet/{fleet_id}", patch(handlers::change_fleet))
        .route("/sol/{sol_id}/fleet/{fleet_id}", delete(handlers::remove_fleet))
        .route("/sol/{sol_id}/fleet/{fleet_id}/stats", post(handlers::get_fleet_stats))
        // Fit handlers
        .route("/sol/{sol_id}/fit", post(handlers::add_fit))
        .route("/sol/{sol_id}/fit/{fit_id}", get(handlers::get_fit))
        .route("/sol/{sol_id}/fit/{fit_id}", patch(handlers::change_fit))
        .route("/sol/{sol_id}/fit/{fit_id}", delete(handlers::remove_fit))
        .route("/sol/{sol_id}/fit/{fit_id}/stats", post(handlers::get_fit_stats))
        .route("/sol/{sol_id}/fit/{fit_id}/validate", post(handlers::validate_fit))
        .route("/sol/{sol_id}/fit/{fit_id}/try-items", post(handlers::try_fit_items))
        .route("/sol/{sol_id}/fit/{fit_id}/opt-dmg", post(handlers::opt_fit_dmg))
        .route("/sol/{sol_id}/fit/{fit_id}/batch", post(handlers::batch_fit))
        // Item handlers
        .route("/sol/{sol_id}/item", post(handlers::add_item))
        .route("/sol/{sol_id}/item/{item_id}", get(handlers::get_item))
        .route("/sol/{sol_id}/item/{item_id}", patch(handlers::change_item))
        .route("/sol/{sol_id}/item/{item_id}", delete(handlers::remove_item))
        .route("/sol/{sol_id}/item/{item_id}/stats", post(handlers::get_item_stats));
    // Development-related handlers
    #[cfg(feature = "dev")]
    let router = router
        .route("/sol/{sol_id}/check", get(handlers::dev_check_sol))
        .route("/sol/{sol_id}/benchmark", post(handlers::dev_benchmark_sol));
    let router = router.with_state(state);

    // Middleware
    let body_limit = BodyLimit {
        max_request_body_size: settings.app.max_request_body_size,
        log_bodies,
    };
    let url_mid = NormalizePathLayer::trim_trailing_slash();
    let general_mid = tower::ServiceBuilder::new()
        .layer(RequestIdLayer)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(
                    |request: &http::Request<Body>| match request.extensions().get::<RequestId>() {
                        Some(request_id) => tracing::error_span!("http", id = %request_id),
                        None => tracing::error_span!("http", id = "unknown"),
                    },
                )
                .on_request(|request: &http::Request<Body>, _span: &Span| {
                    tracing::info!("{RX_PREFIX} {} {}", request.method(), request.uri())
                })
                .on_response(|response: &http::Response<Body>, latency: Duration, _span: &Span| {
                    tracing::info!("{TX_PREFIX} {} generated in {:?}", response.status(), latency)
                }),
        )
        // Default limit of 2 MB is used if it's not overridden or disabled
        .layer(extract::DefaultBodyLimit::disable())
        // Run limit before logging, it replicates logging if limit is broken
        .layer(axum::middleware::from_fn_with_state(
            body_limit,
            limit_request_body_size,
        ))
        // Logging bodies is not free, use it only if it is enabled
        .option_layer(match log_bodies {
            LogBodies::Enabled => Some(axum::middleware::from_fn(log_request_response)),
            LogBodies::Disabled => None,
        });

    // App
    let app = url_mid.layer(router.layer(general_mid));
    let svc_maker = ServiceExt::<extract::Request>::into_make_service(app);

    // Listener/server setup
    let listeners = setup_listeners(settings.network).await;

    // Run server
    let shutdown_data = setup_shutdown();
    let mut servers = tokio::task::JoinSet::new();
    for listener in listeners {
        servers.spawn(
            axum::serve(listener, svc_maker.clone())
                .with_graceful_shutdown(wait_shutdown(shutdown_data.clone()))
                .into_future(),
        );
    }
    while let Some(result) = servers.join_next().await {
        result.unwrap().unwrap();
    }
}
