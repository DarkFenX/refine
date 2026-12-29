use crate::{
    rd::RItemListId,
    svc::calc::LocationKind,
    ud::{UItem, UItemId, UShipKind},
};

impl UItem {
    pub(in crate::svc::calc) fn get_other_uid(&self) -> Option<UItemId> {
        match self {
            Self::Charge(charge) => Some(charge.get_cont_item_uid()),
            Self::Module(module) => module.get_charge_uid(),
            _ => None,
        }
    }
    pub(in crate::svc::calc) fn get_root_loc_kind(&self) -> Option<LocationKind> {
        match self {
            Self::Character(..) => Some(LocationKind::Character),
            Self::Ship(ship) => match ship.get_ship_kind() {
                UShipKind::Ship => Some(LocationKind::Ship),
                UShipKind::Structure => Some(LocationKind::Structure),
                _ => None,
            },
            _ => None,
        }
    }
    pub(in crate::svc::calc) fn get_ship_loc_kind(&self) -> Option<LocationKind> {
        match self {
            Self::Ship(ship) => match ship.get_ship_kind() {
                UShipKind::Ship => Some(LocationKind::Ship),
                UShipKind::Structure => Some(LocationKind::Structure),
                _ => None,
            },
            _ => None,
        }
    }
    pub(in crate::svc::calc) fn is_on_char_root(&self) -> bool {
        matches!(self, Self::Booster(..) | Self::Implant(..))
    }
    pub(in crate::svc::calc) fn is_on_ship_root(&self) -> bool {
        matches!(
            self,
            Self::Charge(..)
                | Self::Module(..)
                | Self::Rig(..)
                | Self::Service(..)
                | Self::Stance(..)
                | Self::Subsystem(..)
        )
    }
    pub(in crate::svc::calc) fn is_on_struct_root(&self) -> bool {
        matches!(
            self,
            Self::Charge(..)
                | Self::Module(..)
                | Self::Rig(..)
                | Self::Service(..)
                | Self::Stance(..)
                | Self::Subsystem(..)
        )
    }
    pub(in crate::svc::calc) fn can_modify_struct_via_ship_loc(&self) -> bool {
        // Hull itself and all items which reside on it directly, as well as their sub-items
        matches!(
            self,
            Self::Charge(..)
                | Self::Module(..)
                | Self::Rig(..)
                | Self::Service(..)
                | Self::Ship(..)
                | Self::Stance(..)
                | Self::Subsystem(..)
        )
    }
    pub(in crate::svc::calc) fn is_owner_modifiable(&self) -> bool {
        matches!(self, Self::Charge(..) | Self::Drone(..) | Self::Fighter(..))
    }
    // Buff-related
    pub(in crate::svc::calc) fn get_proj_buff_item_lists(&self) -> Option<&[RItemListId]> {
        match self {
            Self::Drone(drone) => drone.get_r_item_base().map(|v| v.proj_buff_item_list_rids.as_ref()),
            Self::Fighter(fighter) => fighter.get_r_item_base().map(|v| v.proj_buff_item_list_rids.as_ref()),
            Self::Ship(ship) => ship.get_r_item_base().map(|v| v.proj_buff_item_list_rids.as_ref()),
            _ => None,
        }
    }
}
