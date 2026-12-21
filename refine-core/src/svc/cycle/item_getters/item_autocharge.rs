use super::{cache::CseqBuild, cycling_options::FighterCyclingOptions, item_fighter::get_fighter_cseq_map};
use crate::{
    svc::{SvcCtx, calc::Calc},
    ud::{UAutocharge, UItem},
};

#[must_use]
pub(super) fn make_autocharge_cseq_map(
    cseq_build: &mut CseqBuild,
    ctx: &SvcCtx,
    calc: &mut Calc,
    autocharge: &UAutocharge,
    fighter_co: FighterCyclingOptions,
) -> bool {
    if !autocharge.is_loaded() {
        return false;
    };
    let cont_item_uid = autocharge.get_cont_item_uid();
    // Only fighters carry autocharges
    let UItem::Fighter(cont_fighter) = ctx.u_data.items.get(cont_item_uid) else {
        return false;
    };
    // Autocharge cycles rely on parent item cycles
    let Some(cont_cseq_map) =
        get_fighter_cseq_map(cseq_build.cache(), ctx, calc, cont_item_uid, cont_fighter, fighter_co)
    else {
        return false;
    };
    // If controlling effect is not cycling, item is not cycling either; if it cannot cycle, item
    // cannot either
    let cont_effect_rid = autocharge.get_cont_effect_rid();
    let cont_effect_result = match cont_cseq_map.cseq_get(cont_effect_rid) {
        Some(&cont_effect_cycle) => Ok(cont_effect_cycle),
        None => match cont_cseq_map.failure_get(cont_effect_rid) {
            Some(reason) => Err(reason),
            None => return false,
        },
    };
    let effect_rids = autocharge.get_reffs().unwrap().iter();
    cseq_build.cseq_reserve(effect_rids.len());
    for effect_rid in effect_rids {
        let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
        if !effect.is_active() {
            continue;
        }
        match cont_effect_result {
            Ok(cont_effect_cycle) => cseq_build.cseq_insert(effect_rid, cont_effect_cycle),
            Err(reason) => cseq_build.failure_insert(effect_rid, reason),
        }
    }
    true
}
