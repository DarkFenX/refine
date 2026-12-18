use crate::{
    ad::{AItemId, AModifierSrq},
    rd::{RAttrId, REffect, REffectResist},
    svc::EffectSpec,
    ud::{UData, UItem, UItemId},
    util::DenseId,
};

/// What raw modifier is bound to while it is being constructed.
#[derive(Copy, Clone)]
pub(in crate::svc::calc) enum RawModBinding<'a> {
    NormalTemplate,
    SkillTemplate(AItemId),
    Item {
        u_data: &'a UData,
        item_uid: UItemId,
        item: &'a UItem,
    },
}
impl<'a> RawModBinding<'a> {
    pub(in crate::svc::calc) fn new(u_data: &'a UData, item_uid: UItemId, item: &'a UItem) -> Self {
        Self::Item { u_data, item_uid, item }
    }
    // TODO: check if it is needed for templates
    pub(in crate::svc::calc::modifier) fn get_espec(self, effect: &REffect) -> EffectSpec {
        match self {
            // Templates of item modifiers get the item when resolved, templates of skill modifiers
            // get another affector altogether, so the value does not matter
            Self::NormalTemplate | Self::SkillTemplate(..) => EffectSpec::new(UItemId::new(0), effect.rid),
            Self::Item { item_uid, .. } => EffectSpec::new(item_uid, effect.rid),
        }
    }
    pub(in crate::svc::calc::modifier) fn get_srq_type_aid(
        self,
        mod_srq: &AModifierSrq,
    ) -> Result<AItemId, RawModItemDependentError> {
        match (mod_srq, self) {
            (AModifierSrq::ItemId(type_aid), ..) => Ok(*type_aid),
            (AModifierSrq::SelfRef, Self::NormalTemplate) => Err(RawModItemDependentError),
            (AModifierSrq::SelfRef, Self::SkillTemplate(type_aid)) => Ok(type_aid),
            (AModifierSrq::SelfRef, Self::Item { item, .. }) => Ok(item.get_rendered_type_aid()),
        }
    }
    pub(in crate::svc::calc::modifier) fn get_resist_attr_rid(
        self,
        resist: REffectResist,
    ) -> Result<Option<RAttrId>, RawModItemDependentError> {
        match (resist, self) {
            (REffectResist::Attr(attr_rid), ..) => Ok(Some(attr_rid)),
            (REffectResist::AttrRef(..) | REffectResist::RemoteResistance, Self::NormalTemplate) => {
                Err(RawModItemDependentError)
            }
            // Skills cannot be projected
            (REffectResist::AttrRef(..) | REffectResist::RemoteResistance, Self::SkillTemplate(..)) => Ok(None),
            (.., Self::Item { u_data, item_uid, .. }) => Ok(resist.get_attr_rid(u_data, item_uid)),
        }
    }
}

/// This "error" means raw modifier construction needs the item running the effect, and thus is
/// invalid to be a template.
pub(in crate::svc::calc) struct RawModItemDependentError;
