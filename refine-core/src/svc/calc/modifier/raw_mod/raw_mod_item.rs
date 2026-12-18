use super::{
    binding::{RawModBinding, RawModItemDependentError},
    raw_mod_complete::RawModifier,
    raw_mod_shared::{RawModBody, RawModifierGen},
    raw_mod_skill::RawSkillModTemplate,
};
use crate::{
    ad::AEffectCatId,
    rd::{RAttrId, RBuff, RBuffModifier, REffect, REffectBuffFull, REffectBuffScope, REffectModifier},
    svc::{
        EffectSpec,
        calc::{
            AffecteeFilter, AggrMode, CalcOp, Location, ModAffector, ModStrength, ModifierKind, skill::SkillModStrength,
        },
    },
    ud::UItemId,
};

#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct ItemModAffector {
    pub(in crate::svc::calc) espec: EffectSpec,
    pub(in crate::svc::calc) strength: ModStrength,
}

/// Modifier which is known to come from an item's effect.
pub(in crate::svc::calc) type RawItemModifier = RawModifierGen<ItemModAffector>;
impl RawItemModifier {
    pub(in crate::svc::calc) fn get_affector_attr_rid(&self) -> Option<RAttrId> {
        self.affector.strength.get_affector_attr_rid()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constructors
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RawItemModifier {
    pub(in crate::svc::calc) fn try_from_effect_mod(
        binding: RawModBinding,
        effect: &REffect,
        effect_mod: &REffectModifier,
    ) -> Result<Option<Self>, RawModItemDependentError> {
        let affectee_filter = AffecteeFilter::try_from_effect_affectee_filter(&effect_mod.affectee_filter, binding)?;
        let Some(kind) = get_effect_mod_kind(effect.category, &affectee_filter) else {
            return Ok(None);
        };
        // Only targeted effects can be affected by projected modifier spec (range/resist reduction)
        let (proj_spec, resist_attr_rid) = match kind {
            ModifierKind::Targeted => (effect.proj_mod, get_resist_attr_rid(binding, effect)?),
            _ => (None, None),
        };
        Ok(Some(Self {
            affector: ItemModAffector {
                espec: binding.get_espec(effect),
                strength: ModStrength::from_effect_mod_strength(effect_mod.strength),
            },
            body: RawModBody {
                kind,
                op: CalcOp::from_a_op(effect_mod.op),
                aggr_mode: AggrMode::Stack,
                affectee_filter,
                affectee_attr_rid: effect_mod.affectee_attr_rid,
                buff_type_attr_rid: None,
                proj_spec,
                resist_attr_rid,
                ..
            },
        }))
    }
    pub(in crate::svc::calc) fn try_from_buff_full_mod(
        binding: RawModBinding,
        effect: &REffect,
        buff: &RBuff,
        buff_full: &REffectBuffFull,
        buff_mod: &RBuffModifier,
    ) -> Result<Option<Self>, RawModItemDependentError> {
        Self::try_from_buff(
            binding,
            effect,
            buff,
            buff_full.scope,
            buff_mod,
            None,
            ModStrength::from_effect_mod_strength(buff_full.strength),
        )
    }
    pub(in crate::svc::calc) fn try_from_buff_with_attr(
        binding: RawModBinding,
        effect: &REffect,
        buff: &RBuff,
        buff_scope: REffectBuffScope,
        buff_mod: &RBuffModifier,
        buff_type_attr_rid: Option<RAttrId>,
        buff_str_attr_rid: RAttrId,
    ) -> Result<Option<Self>, RawModItemDependentError> {
        Self::try_from_buff(
            binding,
            effect,
            buff,
            buff_scope,
            buff_mod,
            buff_type_attr_rid,
            ModStrength::Attr(buff_str_attr_rid),
        )
    }
    fn try_from_buff(
        binding: RawModBinding,
        effect: &REffect,
        buff: &RBuff,
        buff_scope: REffectBuffScope,
        buff_mod: &RBuffModifier,
        buff_type_attr_rid: Option<RAttrId>,
        buff_str: ModStrength,
    ) -> Result<Option<Self>, RawModItemDependentError> {
        if !matches!(effect.category, AEffectCatId::ACTIVE | AEffectCatId::TARGET) {
            return Ok(None);
        }
        let mod_affector = ItemModAffector {
            espec: binding.get_espec(effect),
            strength: buff_str,
        };
        Ok(Some(match buff_scope {
            // Special processing for carrier scope. It is unknown how those self-buffs work on
            // non-ship items, since EVE does not have those in game, but we convert those into
            // local modifiers which affect just ship for simplicity of further processing
            REffectBuffScope::Carrier => Self {
                affector: mod_affector,
                body: RawModBody {
                    kind: ModifierKind::Local,
                    op: CalcOp::from_a_op(buff.op),
                    aggr_mode: AggrMode::from_buff(buff),
                    affectee_filter: AffecteeFilter::try_from_buff_affectee_filter(
                        &buff_mod.affectee_filter,
                        Location::Ship,
                        binding,
                    )?,
                    affectee_attr_rid: buff_mod.affectee_attr_rid,
                    buff_type_attr_rid,
                    ..
                },
            },
            // Projected modifiers can be range-reduced and resisted
            REffectBuffScope::Projected(item_list_rid) => Self {
                affector: mod_affector,
                body: RawModBody {
                    kind: ModifierKind::Buff,
                    op: CalcOp::from_a_op(buff.op),
                    aggr_mode: AggrMode::from_buff(buff),
                    affectee_filter: AffecteeFilter::try_from_buff_affectee_filter(
                        &buff_mod.affectee_filter,
                        Location::ItemList(item_list_rid),
                        binding,
                    )?,
                    affectee_attr_rid: buff_mod.affectee_attr_rid,
                    buff_type_attr_rid,
                    proj_spec: effect.proj_mod,
                    resist_attr_rid: get_resist_attr_rid(binding, effect)?,
                    ..
                },
            },
            // Fleet buffs cannot be resisted and range-reduced regardless of what effect says
            REffectBuffScope::Fleet(item_list_rid) => Self {
                affector: mod_affector,
                body: RawModBody {
                    kind: ModifierKind::FleetBuff,
                    op: CalcOp::from_a_op(buff.op),
                    aggr_mode: AggrMode::from_buff(buff),
                    affectee_filter: AffecteeFilter::try_from_buff_affectee_filter(
                        &buff_mod.affectee_filter,
                        Location::ItemList(item_list_rid),
                        binding,
                    )?,
                    affectee_attr_rid: buff_mod.affectee_attr_rid,
                    buff_type_attr_rid,
                    ..
                },
            },
        }))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RawItemModifier {
    /// Make a skill template out of what was constructed from a skill's effect.
    pub(in crate::svc::calc) fn into_skill_template(self, skill_str: SkillModStrength) -> RawSkillModTemplate {
        RawSkillModTemplate {
            affector: skill_str,
            body: self.body,
        }
    }
    /// Make a modifier out of a normal template.
    pub(in crate::svc::calc) fn complete_with_affector_uid(&self, item_uid: UItemId) -> RawModifier {
        self.complete_with_affector(ModAffector::Item(ItemModAffector {
            espec: EffectSpec::new(item_uid, self.affector.espec.effect_rid),
            strength: self.affector.strength,
        }))
    }
    pub(in crate::svc::calc) fn into_complete_as_is(self) -> RawModifier {
        self.complete_with_affector(ModAffector::Item(self.affector))
    }
    #[inline(always)]
    fn complete_with_affector(&self, affector: ModAffector) -> RawModifier {
        RawModifier {
            affector,
            body: self.body,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Support
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_resist_attr_rid(binding: RawModBinding, effect: &REffect) -> Result<Option<RAttrId>, RawModItemDependentError> {
    match effect.proj_mod.and_then(|v| v.resist) {
        Some(resist) => binding.get_resist_attr_rid(resist),
        None => Ok(None),
    }
}

fn get_effect_mod_kind(effect_cat: AEffectCatId, affectee_filter: &AffecteeFilter) -> Option<ModifierKind> {
    if let AffecteeFilter::Direct(loc) = affectee_filter
        && let Location::Item | Location::Other = loc
    {
        return Some(ModifierKind::Local);
    }
    match effect_cat {
        AEffectCatId::PASSIVE | AEffectCatId::ONLINE | AEffectCatId::ACTIVE | AEffectCatId::OVERLOAD => {
            Some(ModifierKind::Local)
        }
        AEffectCatId::SYSTEM => Some(ModifierKind::System),
        AEffectCatId::TARGET => Some(ModifierKind::Targeted),
        _ => None,
    }
}
