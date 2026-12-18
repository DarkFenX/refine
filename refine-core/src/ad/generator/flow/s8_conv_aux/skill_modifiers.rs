// Skills were optimized away to be regular fit items. The optimization relies on skills being not
// modifiable by anything else but the skill itself. This assumption is checked here.

use itertools::Itertools;

use crate::{
    ad::{
        ADataGenerator, AEffect, AEffectAffecteeFilter, AEffectCatId, AEffectId, AEffectLocation, AItemCatId,
        AItemGrpId, AItemId, AModifierSrq,
    },
    util::{RMap, RSet},
};

impl ADataGenerator {
    pub(super) fn check_skill_modifiers(&mut self) {
        let mut skill_grp_ids = RSet::new();
        let mut skill_srq_aids = RSet::new();
        // Map<effect, count of skills which have it>
        let mut skill_effect_aids: RMap<AEffectId, usize> = RMap::new();
        for a_skill in self
            .a_data
            .items
            .data
            .values()
            .filter(|v| v.cat_id == AItemCatId::SKILL)
        {
            skill_grp_ids.insert(a_skill.grp_id);
            skill_srq_aids.extend(a_skill.srqs.iter().map(|v| v.id));
            for a_item_effect in a_skill.effects.iter() {
                *skill_effect_aids.entry(a_item_effect.id).or_default() += 1;
            }
        }
        // No skill items - nothing to worry about
        if skill_grp_ids.is_empty() {
            return;
        }
        // Self-referencing skill requirements need to know carrying item before we can proceed
        let mut selfref_carrier_aids = RMap::new();
        for a_effect in self.a_data.effects.data.values() {
            if a_effect.modifiers.iter().any(|v| {
                matches!(
                    v.affectee_filter,
                    AEffectAffecteeFilter::LocSrq(AEffectLocation::Char, AModifierSrq::SelfRef)
                )
            }) {
                selfref_carrier_aids.insert(a_effect.id, Vec::new());
            }
        }
        if !selfref_carrier_aids.is_empty() {
            for a_item in self.a_data.items.data.values() {
                for a_item_effect in a_item.effects.iter() {
                    if let Some(carrier_aids) = selfref_carrier_aids.get_mut(&a_item_effect.id) {
                        carrier_aids.push(a_item.id);
                    }
                }
            }
        }
        for a_effect in self.a_data.effects.data.values().sorted_unstable_by_key(|v| v.id) {
            // Effect which might attempt to modify skills
            if has_mods_affecting_skills(a_effect, &skill_grp_ids, &skill_srq_aids, &selfref_carrier_aids) {
                let warning = format!(
                    "effect {} has modifiers which may attempt to modify skills",
                    a_effect.id
                );
                self.a_data.warnings.conversion_aux.push(warning);
            }
            // Skill effect which carries buff data
            let Some(&skill_count) = skill_effect_aids.get(&a_effect.id) else {
                continue;
            };
            if a_effect.buff.is_some() {
                let warning = format!(
                    "effect {} is used by {} skills, which are unable to apply defined buff data",
                    a_effect.id, skill_count
                );
                self.a_data.warnings.conversion_aux.push(warning);
            }
            // Skill effect which carries modifiers unusable by skills
            if has_mods_unusable_by_skill(a_effect) {
                let warning = format!(
                    "effect {} is used by {} skills, which are unable to apply some of its modifiers",
                    a_effect.id, skill_count
                );
                self.a_data.warnings.conversion_aux.push(warning);
            }
        }
    }
}

fn has_mods_affecting_skills(
    a_effect: &AEffect,
    skill_grp_ids: &RSet<AItemGrpId>,
    skill_srq_aids: &RSet<AItemId>,
    selfref_carrier_aids: &RMap<AEffectId, Vec<AItemId>>,
) -> bool {
    // In calc, skills reside on character domain and follow all the regular item rules
    a_effect.modifiers.iter().any(|v| match v.affectee_filter {
        AEffectAffecteeFilter::Loc(AEffectLocation::Char) => true,
        AEffectAffecteeFilter::LocGrp(AEffectLocation::Char, grp_id) => skill_grp_ids.contains(&grp_id),
        AEffectAffecteeFilter::LocSrq(AEffectLocation::Char, AModifierSrq::ItemId(srq_aid)) => {
            skill_srq_aids.contains(&srq_aid)
        }
        AEffectAffecteeFilter::LocSrq(AEffectLocation::Char, AModifierSrq::SelfRef) => selfref_carrier_aids
            .get(&a_effect.id)
            .is_some_and(|carrier_aids| carrier_aids.iter().any(|v| skill_srq_aids.contains(v))),
        _ => false,
    })
}

fn has_mods_unusable_by_skill(a_effect: &AEffect) -> bool {
    // A skill can modify itself, and what belongs to its fit's ship, structure and character
    let local_cat = matches!(
        a_effect.category,
        AEffectCatId::PASSIVE | AEffectCatId::ONLINE | AEffectCatId::ACTIVE | AEffectCatId::OVERLOAD
    );
    a_effect.modifiers.iter().any(|v| match v.affectee_filter {
        AEffectAffecteeFilter::Direct(AEffectLocation::Item) => false,
        AEffectAffecteeFilter::Direct(loc)
        | AEffectAffecteeFilter::Loc(loc)
        | AEffectAffecteeFilter::LocGrp(loc, _)
        | AEffectAffecteeFilter::LocSrq(loc, _) => {
            !local_cat
                || matches!(
                    loc,
                    AEffectLocation::Item | AEffectLocation::Other | AEffectLocation::Target
                )
        }
        AEffectAffecteeFilter::OwnSrq(..) => !local_cat,
    })
}
