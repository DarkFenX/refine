use smallvec::SmallVec;

use super::{raw_mod_shared::RawModifierGen, raw_mod_skill::SkillModAffector};
use crate::{
    Value,
    ad::AItemCatId,
    svc::{
        EffectSpec, SvcCtx,
        calc::{
            BrainSource, Calc, CalcModInfoAffector, CalcModificationKey, CalcModificationRole, ItemModAffector,
            ModSource, ModStrength, ModifierKind,
        },
    },
    ud::{UItem, UUnifiedItemKey},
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
    #[inline]
    pub(in crate::svc::calc) fn get_item_espec(&self) -> Option<EffectSpec> {
        match self.affector {
            ModAffector::Item(affector) => Some(affector.espec),
            ModAffector::Skill(..) => None,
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
    #[inline]
    pub(in crate::svc::calc) fn get_modification_role(&self, ctx: &SvcCtx) -> CalcModificationRole {
        match self.affector {
            ModAffector::Item(ItemModAffector { espec, strength }) => {
                // Only regular local modifiers can get into brain
                if let UItem::Implant(..) = ctx.u_data.items.get(espec.item_uid)
                    && matches!(self.body.kind, ModifierKind::Local)
                {
                    return CalcModificationRole::Brain(BrainSource::Implant(espec.item_uid));
                }
                let attr_rid = match strength {
                    ModStrength::Attr(attr_rid) => Some(attr_rid),
                    ModStrength::Hardcoded(..) => None,
                    ModStrength::Custom(custom_str) => custom_str.affector_attr_rid,
                };
                CalcModificationRole::Regular(CalcModificationKey::new(espec.item_uid, attr_rid, self.body.op))
            }
            ModAffector::Skill(SkillModAffector { strength, .. }) => {
                CalcModificationRole::Brain(BrainSource::Skill(strength.type_aid))
            }
        }
    }
    /// More expensive, but comprehensive info about affecting items/attributes
    pub(in crate::svc::calc) fn get_affector_info(&self, ctx: &SvcCtx) -> SmallVec<CalcModInfoAffector, 1> {
        match self.affector {
            ModAffector::Item(ItemModAffector { espec, strength }) => match strength {
                ModStrength::Attr(attr_rid) => SmallVec::from([CalcModInfoAffector {
                    item_ukey: UUnifiedItemKey::Item(espec.item_uid),
                    attr_rid: Some(attr_rid),
                }]),
                ModStrength::Hardcoded(..) => SmallVec::from([CalcModInfoAffector {
                    item_ukey: UUnifiedItemKey::Item(espec.item_uid),
                    attr_rid: None,
                }]),
                ModStrength::Custom(custom_str) => custom_str.get_affector_info(ctx, espec.item_uid),
            },
            ModAffector::Skill(affector) => SmallVec::from([CalcModInfoAffector {
                item_ukey: UUnifiedItemKey::Skill(affector.get_skill_key()),
                attr_rid: affector.strength.attr_rid,
            }]),
        }
    }
    pub(in crate::svc::calc) fn get_mod_val(&self, calc: &mut Calc, ctx: &SvcCtx) -> Option<Value> {
        match self.affector {
            ModAffector::Item(affector) => affector.get_mod_val(calc, ctx),
            ModAffector::Skill(SkillModAffector { fit_uid, strength }) => strength.get_strength(calc, ctx, fit_uid),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        svc::calc::{CalcOp, RawModBody},
        ud::UData,
    };

    impl RawModifier {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { affector, body } = self;
            let RawModBody {
                affectee_attr_rid,
                buff_type_attr_rid,
                proj_spec,
                resist_attr_rid,
                op,
                // Not checked
                kind: _,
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
            // Rounded attributes can be rounded in several ways using their L1 value, it is
            // possible only if nothing is applied after it
            if matches!(op, CalcOp::L2Add | CalcOp::L2Mul)
                && let affectee_attr = u_data.get_rd().get_attr_by_rid(*affectee_attr_rid)
                && affectee_attr.rounding.is_some()
            {
                return Err(Default::default());
            }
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
