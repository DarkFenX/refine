pub use fit_add_service::ServiceAddError;
pub use service::Service;
pub use sol_get_service::ServiceGetError;

mod fit_add_service;
mod fit_iter_services;
mod service;
mod service_move;
mod service_remove;
mod service_set_state;
mod service_set_type_id;
mod sol_get_service;
mod util_add_remove;
