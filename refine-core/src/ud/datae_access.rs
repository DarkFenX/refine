use crate::{
    DpsProfile, ItemId, NpcProp, OptionalReload, PValue, RearmMinion, Spool,
    err::basic::{ItemFoundError, ItemReceiveProjError},
    rd::RData,
    ud::{UData, UFit, UFitId, UFitSkill, UFleetId, UItem, UItemId, UPhysics, USkillKey, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Some basic/uncategorized access methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UData {
    #[inline(always)]
    pub(crate) fn get_rd(&self) -> &RData {
        self.src.get_rd()
    }
    pub(crate) fn get_fits_ship_uids(&self, fit_uids: impl ExactSizeIterator<Item = UFitId>) -> Vec<UItemId> {
        let mut ship_uids = Vec::with_capacity(fit_uids.len());
        for fit_uid in fit_uids {
            let u_fit = self.fits.get(fit_uid);
            let Some(ship_uid) = u_fit.ship else {
                continue;
            };
            ship_uids.push(ship_uid);
        }
        ship_uids
    }
    pub(crate) fn get_fleet_ship_uids(&self, fleet_uid: UFleetId) -> Vec<UItemId> {
        let u_fleet = self.fleets.get(fleet_uid);
        self.get_fits_ship_uids(u_fleet.iter_fits())
    }
    pub(crate) fn get_item_fit_ship_uid(&self, item_uid: UItemId) -> Option<UItemId> {
        let item = self.items.get(item_uid);
        let fit_uid = item.get_fit_uid()?;
        let fit = self.fits.get(fit_uid);
        fit.ship
    }
    pub(crate) fn get_charge_mult(&self, item_uid: UItemId) -> Option<PValue> {
        let cont_item_uid = match self.items.get(item_uid) {
            UItem::Autocharge(autocharge) => autocharge.get_cont_item_uid(),
            UItem::Charge(charge) => charge.get_cont_item_uid(),
            _ => return None,
        };
        match self.items.get(cont_item_uid) {
            UItem::Fighter(fighter) => fighter.get_count_effective().map(|v| v.into_pvalue()),
            _ => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Multi-tiered data fetchers (with priorities override > on-item/on-fit > on-sol)
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UData {
    pub(crate) fn get_fit_uid_reactive_incoming_dps_resolved(&self, fit_uid: UFitId) -> DpsProfile {
        let fit = self.fits.get(fit_uid);
        self.get_fit_reactive_incoming_dps_resolved(fit)
    }
    pub(crate) fn get_fit_reactive_incoming_dps_resolved(&self, fit: &UFit) -> DpsProfile {
        match fit.reactive_incoming_dps {
            Some(dps_profile) => dps_profile,
            None => self.default_incoming_dps,
        }
    }
    pub(crate) fn get_item_spool_resolved(&self, item_uid: UItemId, spool_override: Option<Spool>) -> Spool {
        match spool_override {
            Some(spool) => spool,
            None => {
                let u_item = self.items.get(item_uid);
                match u_item.get_spool_override() {
                    Some(spool) => spool,
                    None => self.default_spool,
                }
            }
        }
    }
    pub(crate) fn get_item_npc_prop_effective(&self, u_item: &UItem) -> Option<NpcProp> {
        if !u_item.get_r_item_flex_data()?.entity_mwd {
            return None;
        }
        u_item.get_npc_prop_override().map(|npc_prop| match npc_prop {
            Some(npc_prop) => npc_prop,
            None => self.default_npc_prop,
        })
    }
    pub(crate) fn get_item_optional_reload_resolved(
        &self,
        item_uid: UItemId,
        optional_reload_override: Option<OptionalReload>,
    ) -> OptionalReload {
        match optional_reload_override {
            Some(optional_reload) => optional_reload,
            None => {
                let u_item = self.items.get(item_uid);
                match u_item.get_optional_reload_override() {
                    Some(optional_reload) => optional_reload,
                    None => self.default_optional_reloads,
                }
            }
        }
    }
    pub(crate) fn get_item_rearm_minion_resolved(
        &self,
        item_uid: UItemId,
        rearm_minions_override: Option<RearmMinion>,
    ) -> RearmMinion {
        match rearm_minions_override {
            Some(rearm_minion) => rearm_minion,
            None => {
                let u_item = self.items.get(item_uid);
                match u_item.get_rearm_minion_override() {
                    Some(rearm_minion) => rearm_minion,
                    None => self.default_rearm_minions,
                }
            }
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Projection-related
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UData {
    pub(crate) fn get_fit_ship_radius(&self, fit_uid: UFitId) -> PValue {
        let Some(ship_uid) = self.fits.get(fit_uid).ship else {
            return PValue::ZERO;
        };
        self.items.get(ship_uid).get_direct_radius()
    }
    pub(crate) fn get_fit_ship_physics(&self, fit_uid: UFitId) -> UPhysics {
        let fit = self.fits.get(fit_uid);
        match fit.ship {
            Some(ship_uid) => *self.items.get(ship_uid).dc_ship().unwrap().get_physics(),
            None => UPhysics::default(),
        }
    }
    pub(crate) fn get_physics_carrier(&self, item_uid: UItemId) -> Option<UItemId> {
        match self.items.get(item_uid) {
            UItem::Autocharge(autocharge) => self.get_physics_carrier(autocharge.get_cont_item_uid()),
            UItem::Booster(booster) => self.fits.get(booster.get_fit_uid()).ship,
            UItem::Character(character) => self.fits.get(character.get_fit_uid()).ship,
            UItem::Charge(charge) => self.get_physics_carrier(charge.get_cont_item_uid()),
            UItem::Drone(..) => Some(item_uid),
            UItem::Fighter(..) => Some(item_uid),
            UItem::FwEffect(..) => None,
            UItem::Implant(implant) => self.fits.get(implant.get_fit_uid()).ship,
            UItem::Module(module) => self.fits.get(module.get_fit_uid()).ship,
            UItem::ProjEffect(..) => None,
            UItem::Service(service) => self.fits.get(service.get_fit_uid()).ship,
            UItem::Rig(rig) => self.fits.get(rig.get_fit_uid()).ship,
            UItem::Ship(..) => Some(item_uid),
            UItem::Stance(stance) => self.fits.get(stance.get_fit_uid()).ship,
            UItem::Subsystem(subsystem) => self.fits.get(subsystem.get_fit_uid()).ship,
            UItem::SwEffect(..) => None,
        }
    }
    // Skills are not items, a skill is an entry of the skill set of its fit
    pub(crate) fn get_fit_skill(&self, skill_key: USkillKey) -> UFitSkill {
        *self
            .fits
            .get(skill_key.fit_uid)
            .skills
            .get(&skill_key.type_aid)
            .unwrap()
    }
    pub(crate) fn get_fit_skill_mut(&mut self, skill_key: USkillKey) -> &mut UFitSkill {
        self.fits
            .get_mut(skill_key.fit_uid)
            .skills
            .get_mut(&skill_key.type_aid)
            .unwrap()
    }
    #[inline(always)]
    pub(crate) fn get_item_id_by_ukey(&self, item_ukey: UUnifiedItemKey) -> ItemId {
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => self.items.get_id_by_uid(item_uid),
            // Skills are not items, and keep their item IDs themselves
            UUnifiedItemKey::Skill(skill_key) => self.get_fit_skill(skill_key).item_id,
        }
    }
    pub(crate) fn get_projectee_uid(&self, projectee_item_id: ItemId) -> Result<UItemId, ProjecteeUidError> {
        let projectee_uid = self
            .items
            .get_projectee_uid_by_id::<ProjecteeUidError>(&projectee_item_id)?;
        let projectee_u_item = self.items.get(projectee_uid);
        if projectee_u_item.get_direct_physics().is_none() {
            return Err(ItemReceiveProjError {
                item_id: projectee_u_item.get_item_id(),
                item_kind: projectee_u_item.get_item_kind(),
            }
            .into());
        }
        Ok(projectee_uid)
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ProjecteeUidError {
    #[error(transparent)]
    ProjecteeNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ProjecteeCantTakeProjs(#[from] ItemReceiveProjError),
}
