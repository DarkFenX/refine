use crate::{
    svc::err::{IntStatItemError, UItemKindVsStatError, UItemLoadedError},
    ud::{UData, UDrone, UFighter, UItem, UItemId, URig, UShip, UShipKind},
};

pub(super) fn check_character(u_data: &UData, item_uid: UItemId) -> Result<(), IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Character(u_character) => u_character.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_ship<SS>(u_data: &UData, item_uid: UItemId) -> Result<&UShip, IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let UItem::Ship(ship) = item else {
        return Err(UItemKindVsStatError { item_uid }.into());
    };
    match ship.is_loaded() {
        true => Ok(ship),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_ship_no_struct<SS>(u_data: &UData, item_uid: UItemId) -> Result<&UShip, IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let ship = match item {
        UItem::Ship(ship) => match ship.get_ship_kind() {
            UShipKind::Ship | UShipKind::Unknown => ship,
            UShipKind::Structure => return Err(UItemKindVsStatError { item_uid }.into()),
        },
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match ship.is_loaded() {
        true => Ok(ship),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_fighter_ship(u_data: &UData, item_uid: UItemId) -> Result<(), IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Ship(ship) => ship.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_fighter_ship_no_struct<SS>(
    u_data: &UData,
    item_uid: UItemId,
) -> Result<&UItem, IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Ship(ship) => match ship.get_ship_kind() {
            UShipKind::Ship | UShipKind::Unknown => ship.is_loaded(),
            UShipKind::Structure => return Err(UItemKindVsStatError { item_uid }.into()),
        },
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(item),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_drone_fighter_ship<SS>(u_data: &UData, item_uid: UItemId) -> Result<&UItem, IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Ship(ship) => ship.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(item),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_drone_fighter_ship_no_struct<SS>(
    u_data: &UData,
    item_uid: UItemId,
) -> Result<(), IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Ship(ship) => match ship.get_ship_kind() {
            UShipKind::Ship | UShipKind::Unknown => ship.is_loaded(),
            UShipKind::Structure => return Err(UItemKindVsStatError { item_uid }.into()),
        },
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_drone_fighter_module<SS>(u_data: &UData, item_uid: UItemId) -> Result<(), IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Module(module) => module.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_drone_module<SS>(u_data: &UData, item_uid: UItemId) -> Result<(), IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Module(module) => module.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_charge_drone_fighter_module<SS>(
    u_data: &UData,
    item_uid: UItemId,
) -> Result<(), IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Charge(charge) => charge.is_loaded(),
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Module(module) => module.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_autocharge_charge_drone_fighter_module<SS>(
    u_data: &UData,
    item_uid: UItemId,
) -> Result<(), IntStatItemError<SS>>
where
    SS: std::error::Error,
{
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Autocharge(autocharge) => autocharge.is_loaded(),
        UItem::Charge(charge) => charge.is_loaded(),
        UItem::Drone(drone) => drone.is_loaded(),
        UItem::Fighter(fighter) => fighter.is_loaded(),
        UItem::Module(module) => module.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_module_service(u_data: &UData, item_uid: UItemId) -> Result<(), IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let is_loaded = match item {
        UItem::Module(module) => module.is_loaded(),
        UItem::Service(service) => service.is_loaded(),
        _ => return Err(UItemKindVsStatError { item_uid }.into()),
    };
    match is_loaded {
        true => Ok(()),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_rig(u_data: &UData, item_uid: UItemId) -> Result<&URig, IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let UItem::Rig(rig) = item else {
        return Err(UItemKindVsStatError { item_uid }.into());
    };
    match rig.is_loaded() {
        true => Ok(rig),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_drone(u_data: &UData, item_uid: UItemId) -> Result<&UDrone, IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let UItem::Drone(drone) = item else {
        return Err(UItemKindVsStatError { item_uid }.into());
    };
    match drone.is_loaded() {
        true => Ok(drone),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}

pub(super) fn check_fighter(u_data: &UData, item_uid: UItemId) -> Result<&UFighter, IntStatItemError<!>> {
    let item = u_data.items.get(item_uid);
    let UItem::Fighter(fighter) = item else {
        return Err(UItemKindVsStatError { item_uid }.into());
    };
    match fighter.is_loaded() {
        true => Ok(fighter),
        false => Err(UItemLoadedError { item_uid }.into()),
    }
}
