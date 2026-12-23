use crate::{
    svc::{
        SvcCtx,
        calc::{Calc, misc::AttrDataId},
    },
    ud::UItemId,
};

/// The same for items which are guaranteed to have the same attribute values.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc) struct CalcTwinsId(AttrDataId);

impl Calc {
    /// Returns nothing if the item is known to have no twins.
    #[inline(always)]
    pub(in crate::svc) fn get_item_twins_id(&mut self, ctx: &SvcCtx, item_uid: UItemId) -> Option<CalcTwinsId> {
        let mut data_id = self.attrs.get_twin_data_id(item_uid);
        if data_id.is_none() && self.attrs.can_find_twins(item_uid) {
            self.attrs.find_twins(ctx.u_data, item_uid);
            data_id = self.attrs.get_twin_data_id(item_uid);
        }
        data_id.map(CalcTwinsId)
    }
}
