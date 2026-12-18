use super::main::UItem;
use crate::rd::{RItemBase, RItemFlexData};

/// Item whose type is available, with its runtime data.
#[derive(Copy, Clone)]
pub(crate) struct ULoadedItemView<'a> {
    pub(crate) item: &'a UItem,
    pub(crate) rib: &'a RItemBase,
    pub(crate) rifd: &'a RItemFlexData,
}
impl<'a> ULoadedItemView<'a> {
    pub(crate) fn try_make(item: &'a UItem) -> Option<Self> {
        // One match for both parts
        let (rib, rifd) = match item {
            UItem::Autocharge(autocharge) => (autocharge.get_r_item_base()?, autocharge.get_r_item_flex_data()?),
            UItem::Booster(booster) => (booster.get_r_item_base()?, booster.get_r_item_flex_data()?),
            UItem::Character(character) => (character.get_r_item_base()?, character.get_r_item_flex_data()?),
            UItem::Charge(charge) => (charge.get_r_item_base()?, charge.get_r_item_flex_data()?),
            UItem::Drone(drone) => (drone.get_r_item_base()?, drone.get_r_item_flex_data()?),
            UItem::Fighter(fighter) => (fighter.get_r_item_base()?, fighter.get_r_item_flex_data()?),
            UItem::FwEffect(fw_effect) => (fw_effect.get_r_item_base()?, fw_effect.get_r_item_flex_data()?),
            UItem::Implant(implant) => (implant.get_r_item_base()?, implant.get_r_item_flex_data()?),
            UItem::Module(module) => (module.get_r_item_base()?, module.get_r_item_flex_data()?),
            UItem::ProjEffect(proj_effect) => (proj_effect.get_r_item_base()?, proj_effect.get_r_item_flex_data()?),
            UItem::Rig(rig) => (rig.get_r_item_base()?, rig.get_r_item_flex_data()?),
            UItem::Service(service) => (service.get_r_item_base()?, service.get_r_item_flex_data()?),
            UItem::Ship(ship) => (ship.get_r_item_base()?, ship.get_r_item_flex_data()?),
            UItem::Stance(stance) => (stance.get_r_item_base()?, stance.get_r_item_flex_data()?),
            UItem::Subsystem(subsystem) => (subsystem.get_r_item_base()?, subsystem.get_r_item_flex_data()?),
            UItem::SwEffect(sw_effect) => (sw_effect.get_r_item_base()?, sw_effect.get_r_item_flex_data()?),
        };
        Some(Self { item, rib, rifd })
    }
}
