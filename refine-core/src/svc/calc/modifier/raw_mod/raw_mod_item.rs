use super::{
    binding::{RawModBinding, RawModItemDependentError},
    raw_mod_complete::RawModifier,
    raw_mod_shared::{RawModBody, RawModifierGen},
    raw_mod_skill::RawSkillModTemplate,
};
use crate::{
    Value,
    ad::AEffectCatId,
    rd::{RAttrId, RBuff, RBuffModifier, REffect, REffectBuffFull, REffectBuffScope, REffectId, REffectModifier},
    svc::{
        EffectSpec, SvcCtx,
        calc::{
            AffecteeFilter, AggrMode, Calc, CalcOp, ItemAddRemoveReviser, Location, ModAffector, ModStrength,
            ModifierKind, skill::SkillModStrength,
        },
    },
    ud::{UData, UItemId},
};

#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct ItemModAffector {
    pub(in crate::svc::calc) espec: EffectSpec,
    pub(in crate::svc::calc) strength: ModStrength,
}
impl ItemModAffector {
    #[inline(always)]
    pub(in crate::svc::calc) fn get_mod_val(self, calc: &mut Calc, ctx: &SvcCtx) -> Option<Value> {
        match self.strength {
            ModStrength::Attr(attr_rid) => Some(
                calc.get_item_attr_rfull(ctx, self.espec.item_uid, attr_rid)
                    .ok()?
                    .modified_l1,
            ),
            ModStrength::Hardcoded(strength) => Some(strength),
            ModStrength::Custom(custom_str) => custom_str.get_strength(calc, ctx, self.espec),
        }
    }
}

/// Modifier of an item's effect.
pub(in crate::svc::calc) type RawItemModifier = RawModifierGen<ItemModAffector>;
impl RawItemModifier {
    pub(in crate::svc::calc) fn get_affector_attr_rid(&self) -> Option<RAttrId> {
        self.affector.strength.get_affector_attr_rid()
    }
    // Revision methods - define if modification value can change upon some action
    pub(in crate::svc::calc) fn get_item_add_remove_reviser(&self) -> Option<ItemAddRemoveReviser> {
        self.affector.strength.get_item_add_remove_reviser()
    }
    pub(in crate::svc::calc) fn modifies_struct_via_ship_loc(&self, u_data: &UData) -> bool {
        // True if the modifier has ship location, but affects a structure too when the fit has one
        let affectee_loc = match self.body.affectee_filter {
            AffecteeFilter::Direct(loc)
            | AffecteeFilter::Loc(loc)
            | AffecteeFilter::LocGrp(loc, _)
            | AffecteeFilter::LocSrq(loc, _) => loc,
            AffecteeFilter::OwnSrq(..) => return false,
        };
        matches!(affectee_loc, Location::Ship)
            && u_data
                .items
                .get(self.affector.espec.item_uid)
                .can_modify_struct_via_ship_loc()
    }
    // Dependency methods - define if modifier registers ad-hoc attribute dependencies with its
    // effect as source
    pub(in crate::svc::calc) fn adds_deps_with_source(&self) -> bool {
        self.affector.strength.adds_deps_with_source()
    }
}

#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct ItemModTemplateAffector {
    pub(in crate::svc::calc) effect_rid: REffectId,
    pub(in crate::svc::calc) strength: ModStrength,
}

pub(in crate::svc::calc) type RawItemModTemplate = RawModifierGen<ItemModTemplateAffector>;
impl RawItemModTemplate {
    pub(in crate::svc::calc) fn get_affector_attr_rid(&self) -> Option<RAttrId> {
        self.affector.strength.get_affector_attr_rid()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constructors
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RawItemModTemplate {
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
            affector: ItemModTemplateAffector {
                effect_rid: effect.rid,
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
        buff_type_attr_rid: RAttrId,
        buff_str_attr_rid: RAttrId,
    ) -> Result<Option<Self>, RawModItemDependentError> {
        Self::try_from_buff(
            binding,
            effect,
            buff,
            buff_scope,
            buff_mod,
            Some(buff_type_attr_rid),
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
        let mod_affector = ItemModTemplateAffector {
            effect_rid: effect.rid,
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
impl RawItemModTemplate {
    /// Make a skill template out of what was constructed from a skill's effect.
    pub(in crate::svc::calc) fn into_skill_template(self, skill_str: SkillModStrength) -> RawSkillModTemplate {
        RawSkillModTemplate {
            affector: skill_str,
            body: self.body,
        }
    }
    /// Make a modifier out of a template, with the item running its effect.
    pub(in crate::svc::calc) fn complete_with_affector_uid(&self, item_uid: UItemId) -> RawItemModifier {
        RawItemModifier {
            affector: ItemModAffector {
                espec: EffectSpec::new(item_uid, self.affector.effect_rid),
                strength: self.affector.strength,
            },
            body: self.body,
        }
    }
}

impl RawItemModifier {
    #[inline(always)]
    pub(in crate::svc::calc) fn into_complete(self) -> RawModifier {
        RawModifier {
            affector: ModAffector::Item(self.affector),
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
