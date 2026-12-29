use crate::{
    svc::calc::Location,
    ud::{UFitId, UFits, UItem, UShipKind},
};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) enum LocationKind {
    Ship,
    Structure,
    Character,
}
impl LocationKind {
    /// Location kind of a modifier which affects the fit its affector item belongs to.
    #[inline(always)]
    pub(in crate::svc::calc) fn try_from_local(
        loc: Location,
        affector_item: &UItem,
        fit_uid: UFitId,
        fits: &UFits,
    ) -> Result<Self, &'static str> {
        match loc {
            Location::Ship => match fits.get(fit_uid).ship_kind {
                UShipKind::Structure if affector_item.can_modify_struct_via_ship_loc() => Ok(Self::Structure),
                _ => Ok(Self::Ship),
            },
            _ => loc.try_into(),
        }
    }
}
impl TryFrom<Location> for LocationKind {
    type Error = &'static str;

    fn try_from(value: Location) -> Result<Self, Self::Error> {
        match value {
            Location::Ship => Ok(Self::Ship),
            Location::Structure => Ok(Self::Structure),
            Location::Char => Ok(Self::Character),
            _ => Err("unable to convert modifier location to location kind"),
        }
    }
}
impl TryFrom<UShipKind> for LocationKind {
    type Error = &'static str;

    fn try_from(value: UShipKind) -> Result<Self, Self::Error> {
        match value {
            UShipKind::Ship => Ok(Self::Ship),
            UShipKind::Structure => Ok(Self::Structure),
            _ => Err("unable to convert ship kind to location kind"),
        }
    }
}
