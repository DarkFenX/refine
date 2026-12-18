use crate::{
    Autocharge, Booster, Character, Charge, Drone, Fighter, FwEffect, Implant, Item, ItemId, Module, ProjEffect, Rig,
    Service, Ship, Skill, Sol, Stance, Subsystem, SwEffect,
    err::basic::ItemFoundError,
    sol::SolCore,
    ud::{UItem, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_item(&mut self, item_id: &ItemId) -> Result<Item<'_>, ItemGetError> {
        let sol = self.inner_mut();
        let item_ukey = sol.internal_get_sol_item_ukey(item_id)?;
        Ok(sol.internal_get_item(item_ukey))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ItemGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_get_sol_item_ukey(&self, item_id: &ItemId) -> Result<UUnifiedItemKey, ItemGetError> {
        Ok(self.u_data.items.get_ukey_by_id_err(item_id)?)
    }
    pub(in crate::api::item::item) fn internal_get_item(&mut self, item_ukey: UUnifiedItemKey) -> Item<'_> {
        let item_uid = match item_ukey {
            UUnifiedItemKey::Item(item_uid) => item_uid,
            UUnifiedItemKey::Skill(skill_key) => return Item::Skill(Skill::new(self, skill_key)),
        };
        let u_item = self.u_data.items.get(item_uid);
        match u_item {
            UItem::Autocharge(..) => Item::Autocharge(Autocharge::new(self, item_uid)),
            UItem::Booster(..) => Item::Booster(Booster::new(self, item_uid)),
            UItem::Character(..) => Item::Character(Character::new(self, item_uid)),
            UItem::Charge(..) => Item::Charge(Charge::new(self, item_uid)),
            UItem::Drone(..) => Item::Drone(Drone::new(self, item_uid)),
            UItem::Fighter(..) => Item::Fighter(Fighter::new(self, item_uid)),
            UItem::FwEffect(..) => Item::FwEffect(FwEffect::new(self, item_uid)),
            UItem::Implant(..) => Item::Implant(Implant::new(self, item_uid)),
            UItem::Module(..) => Item::Module(Module::new(self, item_uid)),
            UItem::ProjEffect(..) => Item::ProjEffect(ProjEffect::new(self, item_uid)),
            UItem::Rig(..) => Item::Rig(Rig::new(self, item_uid)),
            UItem::Service(..) => Item::Service(Service::new(self, item_uid)),
            UItem::Ship(..) => Item::Ship(Ship::new(self, item_uid)),
            UItem::Stance(..) => Item::Stance(Stance::new(self, item_uid)),
            UItem::Subsystem(..) => Item::Subsystem(Subsystem::new(self, item_uid)),
            UItem::SwEffect(..) => Item::SwEffect(SwEffect::new(self, item_uid)),
        }
    }
}
