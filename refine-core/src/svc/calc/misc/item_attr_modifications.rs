use crate::{AttrId, ItemId, Op, PValue, UnitInterval, Value, svc::calc::CalcModInfoAffector, ud::UData};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Single modification applied to an item attribute.
#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Clone)]
pub struct Modification {
    pub op: Op,
    pub initial_str: Value,
    pub range_mult: Option<PValue>,
    pub resist_mult: Option<UnitInterval>,
    pub stacking_mult: Option<UnitInterval>,
    pub applied_str: Value,
    pub affectors: Vec<Affector>,
}

/// Item and its attribute which contributed to a modification.
///
/// Not all affectors have attribute specified, some use hardcoded values.
#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct Affector {
    pub item_id: ItemId,
    pub attr_id: Option<AttrId>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Affector {
    pub(crate) fn from_calc(calc_affector: CalcModInfoAffector, u_data: &UData) -> Self {
        let CalcModInfoAffector { item_ukey, attr_rid } = calc_affector;
        Self {
            item_id: u_data.get_item_id_by_ukey(item_ukey),
            attr_id: attr_rid.map(|attr_rid| AttrId::from_aid(u_data.get_rd().get_attr_by_rid(attr_rid).aid)),
        }
    }
}
