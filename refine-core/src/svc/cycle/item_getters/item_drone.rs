use super::{cache::CseqBuild, cycling_options::DroneCyclingOptions};
use crate::{
    svc::{
        SvcCtx,
        calc::Calc,
        cycle::{Chargedness, CycleActive, CycleDataFull, CycleFailureReason, CycleSeq, seq_var_loop_sin::CSeqLoopSin},
        funcs,
    },
    ud::{UDrone, UItemId},
};

#[must_use]
pub(super) fn make_drone_cseq_map(
    cseq_build: &mut CseqBuild,
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    drone: &UDrone,
    drone_co: DroneCyclingOptions,
) -> bool {
    // Drones read no cycling options
    let DroneCyclingOptions = drone_co;
    if !drone.is_loaded() {
        return false;
    };
    for effect_rid in drone.get_reffs().unwrap().iter() {
        let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
        if !effect.is_active_with_duration {
            continue;
        }
        let Some(duration) = funcs::get_effect_duration_s(ctx, calc, item_uid, effect) else {
            cseq_build.failure_insert(effect_rid, CycleFailureReason::NoDuration);
            continue;
        };
        // Assume all drone effects just repeat themselves - ignoring all settings, self-destruction
        // flags, limited charges & reloads
        cseq_build.cseq_insert(
            effect_rid,
            CycleSeq::LoopSin(CSeqLoopSin {
                data: CycleDataFull {
                    active: CycleActive {
                        duration,
                        chargedness: Chargedness::NotUsed,
                    },
                    soft_dt: None,
                },
                hard_dt: None,
            }),
        );
    }
    true
}
