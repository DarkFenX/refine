use super::shared::reactive_hardener_update_effect;
use crate::{
    ad::{AAttrId, AEffectId},
    nd::NEffect,
};

const EFFECT_AID: AEffectId = AEffectId::ADAPTIVE_SHIELD_HARDENER;

pub(in crate::nd::effect) fn mk_n_effect() -> NEffect {
    NEffect {
        aid: EFFECT_AID,
        adg_update_effect_fn: Some(|a_effect, a_warnings| {
            reactive_hardener_update_effect(
                EFFECT_AID,
                a_effect,
                a_warnings,
                [
                    AAttrId::SHIELD_EM_DMG_RESONANCE,
                    AAttrId::SHIELD_THERM_DMG_RESONANCE,
                    AAttrId::SHIELD_KIN_DMG_RESONANCE,
                    AAttrId::SHIELD_EXPL_DMG_RESONANCE,
                ],
            )
        }),
        ..
    }
}
