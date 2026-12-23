use super::{
    pp_fighter_count::{fighter_count_postproc_fast, fighter_count_postproc_info},
    pp_sec_status::{sec_status_postproc_fast, sec_status_postproc_info},
};
use crate::{
    rd::RAttrId,
    svc::{
        AttrSpec, SvcCtx,
        calc::{
            AttrValInfo, Calc, CalcAttrVals,
            calce_reactive::{
                rah_em_resonance_postproc_fast, rah_em_resonance_postproc_info, rah_expl_resonance_postproc_fast,
                rah_expl_resonance_postproc_info, rah_kin_resonance_postproc_fast, rah_kin_resonance_postproc_info,
                rah_therm_resonance_postproc_fast, rah_therm_resonance_postproc_info, rsh_em_resonance_postproc_fast,
                rsh_em_resonance_postproc_info, rsh_expl_resonance_postproc_fast, rsh_expl_resonance_postproc_info,
                rsh_kin_resonance_postproc_fast, rsh_kin_resonance_postproc_info, rsh_therm_resonance_postproc_fast,
                rsh_therm_resonance_postproc_info,
            },
        },
    },
    ud::UItemId,
};

#[derive(Copy, Clone)]
pub(in crate::svc::calc) enum ItemAttrPostproc {
    Override, // Value is set from the outside
    FighterCount,
    SecStatus,
    // Reactive hardener - shield
    RshEm,
    RshThermal,
    RshKinetic,
    RshExplosive,
    // Reactive hardener - armor
    RahEm,
    RahThermal,
    RahKinetic,
    RahExplosive,
}
impl ItemAttrPostproc {
    /// Tells if postprocessing can give different results for items which have equal twin keys.
    pub(super) fn is_item_specific(self) -> bool {
        match self {
            // Count of fighters is a part of the twin key
            Self::FighterCount => false,
            _ => true,
        }
    }
    pub(in crate::svc::calc) fn fast(
        self,
        calc: &mut Calc,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
        val: CalcAttrVals,
    ) -> CalcAttrVals {
        match self {
            Self::Override => calc.postproc_override_fast(AttrSpec::new(item_uid, attr_rid), val),
            Self::FighterCount => fighter_count_postproc_fast(ctx, item_uid, val),
            Self::SecStatus => sec_status_postproc_fast(ctx, item_uid, val),
            // Reactive hardener - shield
            Self::RshEm => rsh_em_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RshThermal => rsh_therm_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RshKinetic => rsh_kin_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RshExplosive => rsh_expl_resonance_postproc_fast(calc, ctx, item_uid),
            // Reactive hardener - armor
            Self::RahEm => rah_em_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RahThermal => rah_therm_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RahKinetic => rah_kin_resonance_postproc_fast(calc, ctx, item_uid),
            Self::RahExplosive => rah_expl_resonance_postproc_fast(calc, ctx, item_uid),
        }
    }
    pub(in crate::svc::calc) fn info(
        self,
        calc: &mut Calc,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
        info: AttrValInfo,
    ) -> AttrValInfo {
        match self {
            Self::Override => calc.postproc_override_info(AttrSpec::new(item_uid, attr_rid)),
            Self::FighterCount => fighter_count_postproc_info(ctx, item_uid),
            Self::SecStatus => sec_status_postproc_info(ctx, item_uid),
            // Reactive hardener - shield
            Self::RshEm => rsh_em_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RshThermal => rsh_therm_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RshKinetic => rsh_kin_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RshExplosive => rsh_expl_resonance_postproc_info(calc, ctx, item_uid, info),
            // Reactive hardener - armor
            Self::RahEm => rah_em_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RahThermal => rah_therm_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RahKinetic => rah_kin_resonance_postproc_info(calc, ctx, item_uid, info),
            Self::RahExplosive => rah_expl_resonance_postproc_info(calc, ctx, item_uid, info),
        }
    }
}
