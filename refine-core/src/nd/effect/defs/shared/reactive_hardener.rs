use crate::ad::{
    AAttrId, AEffect, AEffectAffecteeFilter, AEffectId, AEffectLocation, AEffectModStrength, AEffectModifier, AOp,
};

pub(in crate::nd::effect::defs) fn reactive_hardener_update_effect(
    effect_aid: AEffectId,
    a_effect: &mut AEffect,
    a_warnings: &mut Vec<String>,
    reso_attr_aids: [AAttrId; 4],
) {
    if !a_effect.modifiers.is_empty() {
        let warning = format!("effect {effect_aid}: reactive hardener effect has modifiers, overwriting them");
        a_warnings.push(warning);
        a_effect.modifiers.clear();
    }
    a_effect
        .modifiers
        .extend(reso_attr_aids.into_iter().map(|attr_aid| AEffectModifier {
            strength: AEffectModStrength::Attr(attr_aid),
            op: AOp::PreMul,
            affectee_filter: AEffectAffecteeFilter::Direct(AEffectLocation::Ship),
            affectee_attr_id: attr_aid,
        }));
}
