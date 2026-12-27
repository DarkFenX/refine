use crate::{
    OptionalReload, PValue, UnitInterval, Value,
    svc::{
        Calc, SvcCtx, Vast,
        cycle::CseqCache,
        err::IntStatItemError,
        vast::stats::{
            cap::sim::{
                prepare::{StatCapSimStaggerInt, prepare_events},
                queue::CapSimEventQueueKind,
                sim::{CapSim, StatCapSim},
            },
            item_checks::check_ship,
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_cap_sim(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        cap_perc: UnitInterval,
        optional_reloads: Option<OptionalReload>,
        stagger: &StatCapSimStaggerInt,
        nosf_projectee_item_uid: Option<UItemId>,
    ) -> Result<StatCapSim, IntStatItemError<!>> {
        let ship = check_ship(ctx.u_data, item_uid)?;
        let max_cap = Self::get_stat_item_cap_amount(ctx, calc, item_uid).unwrap();
        let recharge_time_ms = calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().recharge_rate, Value::ZERO);
        let recharge_time_s = match recharge_time_ms < Value::FLOAT_TOLERANCE {
            true => None,
            false => Some(PValue::from_finite_value_clamped(recharge_time_ms / Value::THOUSAND)),
        };
        let start_cap = max_cap * cap_perc.into_pvalue();
        let fit_data = self.get_fit_data(ship.get_fit_uid());
        let (events, injector_events) = prepare_events(
            cseq_cache,
            ctx,
            calc,
            self,
            optional_reloads,
            stagger,
            nosf_projectee_item_uid,
            fit_data,
            item_uid,
        );
        Ok(match CapSimEventQueueKind::make(events) {
            CapSimEventQueueKind::Vec(events) => {
                CapSim::new(start_cap, max_cap, recharge_time_s, events, injector_events).run()
            }
            CapSimEventQueueKind::Heap(events) => {
                CapSim::new(start_cap, max_cap, recharge_time_s, events, injector_events).run()
            }
        })
    }
}
