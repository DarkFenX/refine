use smallvec::{SmallVec, smallvec};

use super::{raw_mod_shared::RawModifierGen, raw_mod_skill::SkillModAffector};
use crate::{
    Value,
    ad::AItemCatId,
    rd::RAttrId,
    svc::{
        EffectSpec, SvcCtx,
        calc::{
            Calc, CalcModInfoAffector, CalcModificationKey, ItemAddRemoveReviser, ItemModAffector, ModSource,
            ModStrength,
        },
    },
    ud::UUnifiedItemKey,
};

/// What a modifier comes from, with what defines its strength.
#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) enum ModAffector {
    Item(ItemModAffector),
    Skill(SkillModAffector),
}

/// Modifier of an item's effect or of a skill, the kind registers and calculation work with.
pub(in crate::svc::calc) type RawModifier = RawModifierGen<ModAffector>;
impl RawModifier {
    #[inline]
    pub(in crate::svc::calc) fn get_source(&self) -> ModSource {
        match self.affector {
            ModAffector::Item(affector) => ModSource::Item(affector.espec),
            ModAffector::Skill(affector) => ModSource::Skill(affector.get_skill_key()),
        }
    }
    // TODO: check if it is needed on general modifier
    /// Affector effect of a modifier which is known to come from an item.
    ///
    /// Skills apply only local modifiers which they do not generate, so whatever is specific to
    /// other modifiers (projected, buff, custom, stored ones) can use it.
    #[inline]
    pub(in crate::svc::calc) fn get_item_espec(&self) -> EffectSpec {
        match self.affector {
            ModAffector::Item(affector) => affector.espec,
            ModAffector::Skill(..) => unreachable!("modifier is expected to come from an item"),
        }
    }
    /// Category of what the modifier comes from.
    #[inline]
    pub(in crate::svc::calc) fn get_affector_cat_id(&self, ctx: &SvcCtx) -> AItemCatId {
        match self.affector {
            ModAffector::Item(affector) => {
                let affector_item = ctx.u_data.items.get(affector.espec.item_uid);
                affector_item.get_r_item_base().unwrap().cat_id
            }
            // Skills are not items, and types they come from are detected as skills by category
            ModAffector::Skill(..) => AItemCatId::SKILL,
        }
    }
    pub(in crate::svc::calc) fn get_affector_attr_rid(&self) -> Option<RAttrId> {
        match self.affector {
            ModAffector::Item(affector) => affector.strength.get_affector_attr_rid(),
            // Skill changes clear attributes affected by skill modifiers directly
            ModAffector::Skill(..) => None,
        }
    }
    #[inline]
    pub(in crate::svc::calc) fn get_modification_key(&self) -> CalcModificationKey {
        match self.affector {
            ModAffector::Item(ItemModAffector { espec, strength }) => match strength {
                ModStrength::Attr(attr_rid) => {
                    CalcModificationKey::from_item(espec.item_uid, Some(attr_rid), self.body.op)
                }
                ModStrength::Hardcoded(..) => CalcModificationKey::from_item(espec.item_uid, None, self.body.op),
                ModStrength::Custom(custom_str) => {
                    CalcModificationKey::from_item(espec.item_uid, custom_str.affector_attr_rid, self.body.op)
                }
            },
            ModAffector::Skill(SkillModAffector { strength, .. }) => {
                CalcModificationKey::from_skill(strength.type_aid, strength.attr_rid, self.body.op)
            }
        }
    }
    /// More expensive, but comprehensive info about affecting items/attributes
    pub(in crate::svc::calc) fn get_affector_info(&self, ctx: &SvcCtx) -> SmallVec<[CalcModInfoAffector; 1]> {
        match self.affector {
            ModAffector::Item(ItemModAffector { espec, strength }) => match strength {
                ModStrength::Attr(attr_rid) => smallvec![CalcModInfoAffector {
                    item_ukey: UUnifiedItemKey::Item(espec.item_uid),
                    attr_rid: Some(attr_rid),
                }],
                ModStrength::Hardcoded(..) => smallvec![CalcModInfoAffector {
                    item_ukey: UUnifiedItemKey::Item(espec.item_uid),
                    attr_rid: None
                }],
                ModStrength::Custom(custom_str) => custom_str.get_affector_info(ctx, espec.item_uid),
            },
            ModAffector::Skill(affector) => smallvec![CalcModInfoAffector {
                item_ukey: UUnifiedItemKey::Skill(affector.get_skill_key()),
                attr_rid: affector.strength.attr_rid,
            }],
        }
    }
    pub(in crate::svc::calc) fn get_mod_val(&self, calc: &mut Calc, ctx: &SvcCtx) -> Option<Value> {
        match self.affector {
            ModAffector::Item(ItemModAffector { espec, strength }) => match strength {
                ModStrength::Attr(attr_rid) => {
                    Some(calc.get_item_attr_rfull(ctx, espec.item_uid, attr_rid).ok()?.dogma)
                }
                ModStrength::Hardcoded(strength) => Some(strength),
                ModStrength::Custom(custom_str) => custom_str.get_strength(calc, ctx, espec),
            },
            ModAffector::Skill(SkillModAffector { fit_uid, strength }) => strength.get_strength(calc, ctx, fit_uid),
        }
    }
    // Revision methods - define if modification value can change upon some action
    pub(in crate::svc::calc) fn get_item_add_remove_reviser(&self) -> Option<ItemAddRemoveReviser> {
        match self.affector {
            ModAffector::Item(affector) => affector.strength.get_item_add_remove_reviser(),
            ModAffector::Skill(..) => None,
        }
    }
    // Dependency methods - define if modifier registers ad-hoc attribute dependencies with its
    // effect as source
    pub(in crate::svc::calc) fn adds_deps_with_source(&self) -> bool {
        match self.affector {
            ModAffector::Item(affector) => affector.strength.adds_deps_with_source(),
            ModAffector::Skill(..) => false,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, svc::calc::RawModBody, ud::UData};

    impl RawModifier {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { affector, body } = self;
            let RawModBody {
                affectee_attr_rid,
                buff_type_attr_rid,
                proj_spec,
                resist_attr_rid,
                // Not checked
                kind: _,
                op: _,
                aggr_mode: _,
                affectee_filter: _,
            } = body;
            match affector {
                ModAffector::Item(ItemModAffector { espec, strength }) => {
                    espec.consistency_check(u_data, true)?;
                    strength.consistency_check(u_data)?;
                }
                ModAffector::Skill(SkillModAffector { fit_uid, strength }) => {
                    fit_uid.consistency_check(u_data)?;
                    if let Some(attr_rid) = strength.attr_rid {
                        attr_rid.consistency_check(u_data)?;
                    }
                }
            }
            affectee_attr_rid.consistency_check(u_data)?;
            if let Some(attr_rid) = *buff_type_attr_rid {
                attr_rid.consistency_check(u_data)?;
            }
            if let Some(mspec) = proj_spec.as_ref() {
                mspec.consistency_check(u_data)?;
            }
            if let Some(attr_rid) = *resist_attr_rid {
                attr_rid.consistency_check(u_data)?;
            }
            Ok(())
        }
    }
}
