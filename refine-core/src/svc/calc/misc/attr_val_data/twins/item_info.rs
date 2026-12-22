use super::{filter::TwinFilterPosition, set::TwinSetPosition};

#[derive(Copy, Clone)]
pub(in crate::svc::calc::misc::attr_val_data) struct ItemTwinInfo {
    /// Item's filter counter position.
    ///
    /// Used to avoid rebuilding filter key & lookup using it.
    pub(super) filter_position: TwinFilterPosition,
    /// Item's UID position in twin set.
    ///
    /// Used to tell if item hasn't looked for twins since last separation, and to quickly take item
    /// from the twin set.
    pub(super) set_position: TwinSetPosition,
}
impl ItemTwinInfo {
    pub(in crate::svc::calc::misc::attr_val_data) const NONE: Self = Self {
        filter_position: TwinFilterPosition::NONE,
        set_position: TwinSetPosition::NONE,
    };
}
