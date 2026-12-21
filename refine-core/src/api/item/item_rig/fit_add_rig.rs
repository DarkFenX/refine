use crate::{
    AddMode, Fit, ItemTypeId, RemoveMode, Rig,
    ad::AItemId,
    api::item::shared::{add_to_ordered, get_ordered_add_pos, get_ordered_add_undo_mode, return_to_ordered},
    err::basic::RigPosLimitError,
    sol::{SolCore, UndoStep},
    ud::{UFitId, UItem, UItemId, URig},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn add_rig(&mut self, pos_mode: AddMode, type_id: ItemTypeId) -> Result<Rig<'_>, RigAddError> {
        let rig_uid = self.sol.internal_add_rig(self.uid, pos_mode, type_id.into_aid())?;
        Ok(Rig::new(self.sol, rig_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RigAddError {
    #[error(transparent)]
    RigPosLimit(#[from] RigPosLimitError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_rig(
        &mut self,
        fit_uid: UFitId,
        pos_mode: AddMode,
        type_aid: AItemId,
    ) -> Result<UItemId, RigPosLimitError> {
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).rigs;
        // Calculate position for the rig before changing anything, since the rig or rigs it
        // shifts might need a position past the last one
        let Some(pos) = get_ordered_add_pos(u_fit_rack, pos_mode) else {
            return Err(RigPosLimitError {
                fit_id: self.u_data.fits.get_ext_id_by_int_id(fit_uid),
            });
        };
        let item_id = self.u_data.items.alloc_id();
        let u_rig = URig::new(item_id, type_aid, fit_uid, true, pos, self.u_data.src.get_rd());
        let u_item = UItem::Rig(u_rig);
        let rig_uid = self.u_data.items.add(u_item);
        // Check if there is a rig on position we want to have rig, and if yes, remove it before
        // adding new one
        if let AddMode::Replace(..) = pos_mode
            && let Some(old_rig_uid) = u_fit_rack.get(pos)
        {
            self.internal_remove_rig(old_rig_uid, RemoveMode::Free);
        }
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).rigs;
        add_to_ordered(u_fit_rack, &mut self.u_data.items, rig_uid, pos, pos_mode);
        SolCore::util_add_rig(&mut self.u_data, &mut self.svc, rig_uid, &mut self.reuse.eupdates);
        if self.undo.is_recording() {
            self.undo
                .record(UndoStep::RigAdded(rig_uid, get_ordered_add_undo_mode(pos_mode)));
        }
        Ok(rig_uid)
    }
    pub(in crate::api) fn internal_reattach_rig(&mut self, rig_uid: UItemId, pos_mode: RemoveMode) {
        self.u_data.items.reattach(rig_uid);
        let u_rig = self.u_data.items.get(rig_uid).dc_rig().unwrap();
        let fit_uid = u_rig.get_fit_uid();
        let pos = u_rig.get_pos();
        // Put rig back to the position it was removed from
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).rigs;
        return_to_ordered(u_fit_rack, &mut self.u_data.items, rig_uid, pos, pos_mode);
        SolCore::util_add_rig(&mut self.u_data, &mut self.svc, rig_uid, &mut self.reuse.eupdates);
    }
}
