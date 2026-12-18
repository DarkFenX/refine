use crate::{
    EffectMode,
    ad::{AEffectId, AItemId},
    rd::{RData, REffectId},
    ud::{UEffectModes, UFitSkill},
    util::RMap,
};

/// Skills of a fit.
///
/// Skills are not stored as items as an optimization measure: a character has hundreds of them, and
/// as items they take too much memory & processing to set up an all 5 character up. So, instead of
/// that, we store simplified representations of those here.
#[derive(Clone)]
pub(crate) struct UFitSkills {
    data: RMap<AItemId, UFitSkill>,
    // Only for skills which have effect mode overrides
    effect_modes: RMap<AItemId, UEffectModes>,
}
impl UFitSkills {
    pub(in crate::ud) fn new() -> Self {
        Self {
            data: RMap::new(),
            effect_modes: RMap::new(),
        }
    }
    // Query methods
    #[inline]
    pub(crate) fn get(&self, type_aid: &AItemId) -> Option<&UFitSkill> {
        self.data.get(type_aid)
    }
    pub(crate) fn type_ids(&self) -> impl ExactSizeIterator<Item = AItemId> {
        self.data.keys().copied()
    }
    pub(crate) fn get_effect_mode_by_rid(&self, type_aid: &AItemId, effect_rid: REffectId) -> EffectMode {
        match self.effect_modes.get(type_aid) {
            Some(effect_modes) => effect_modes.get_by_rid(effect_rid),
            None => EffectMode::default(),
        }
    }
    pub(crate) fn get_effect_mode_by_aid(&self, type_aid: &AItemId, effect_aid: &AEffectId) -> EffectMode {
        match self.effect_modes.get(type_aid) {
            Some(effect_modes) => effect_modes.get_by_aid(effect_aid),
            None => EffectMode::default(),
        }
    }
    pub(crate) fn iter_effect_mode_overrides(
        &self,
        type_aid: &AItemId,
    ) -> Option<impl ExactSizeIterator<Item = (AEffectId, EffectMode)> + '_> {
        self.effect_modes
            .get(type_aid)
            .map(|effect_modes| effect_modes.iter_overrides_with_aids())
    }
    // Modification methods
    pub(crate) fn insert(&mut self, type_aid: AItemId, fit_skill: UFitSkill) {
        self.data.insert(type_aid, fit_skill);
    }
    pub(crate) fn get_mut(&mut self, type_aid: &AItemId) -> Option<&mut UFitSkill> {
        self.data.get_mut(type_aid)
    }
    pub(crate) fn remove(&mut self, type_aid: &AItemId) -> Option<(UFitSkill, Option<UEffectModes>)> {
        let fit_skill = self.data.remove(type_aid)?;
        Some((fit_skill, self.effect_modes.remove(type_aid)))
    }
    pub(crate) fn restore_effect_modes(&mut self, type_aid: AItemId, effect_modes: UEffectModes) {
        self.effect_modes.insert(type_aid, effect_modes);
    }
    pub(crate) fn set_effect_mode(
        &mut self,
        type_aid: AItemId,
        effect_aid: AEffectId,
        effect_mode: EffectMode,
        r_data: &RData,
    ) -> EffectMode {
        let effect_modes = self.effect_modes.entry(type_aid).or_insert_with(UEffectModes::new);
        let old_effect_mode = effect_modes.set_by_aid(effect_aid, effect_mode, r_data);
        let has_emo_for_current_src = effect_modes.has_overrides_for_current_src();
        if !effect_modes.has_overrides() {
            self.effect_modes.remove(&type_aid);
        }
        self.data.get_mut(&type_aid).unwrap().has_emo_for_current_src = has_emo_for_current_src;
        old_effect_mode
    }
    pub(crate) fn r_data_changed(&mut self, r_data: &RData) {
        for (type_aid, effect_modes) in self.effect_modes.iter_mut() {
            effect_modes.update_rids(r_data);
            self.data.get_mut(type_aid).unwrap().has_emo_for_current_src = effect_modes.has_overrides_for_current_src();
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        ud::{UData, UFitId, USkillKey, UUnifiedItemKey},
    };

    impl UFitSkills {
        pub(crate) fn len(&self) -> usize {
            self.data.len()
        }
        pub(crate) fn contains_type_id(&self, type_aid: &AItemId) -> bool {
            self.data.contains_key(type_aid)
        }
        pub(in crate::ud) fn consistency_check(&self, u_data: &UData, fit_uid: UFitId) -> DebugResult {
            let Self { data, effect_modes } = self;
            for (&type_aid, fit_skill) in data.iter() {
                // Skill ID has to lead back to the skill
                let skill_key = USkillKey::new(fit_uid, type_aid);
                if u_data.items.get_ukey_by_id(&fit_skill.item_id) != Some(UUnifiedItemKey::Skill(skill_key)) {
                    return Err(Default::default());
                }
                let has_effect_modes = effect_modes
                    .get(&type_aid)
                    .is_some_and(|effect_modes| effect_modes.has_overrides_for_current_src());
                if fit_skill.has_emo_for_current_src != has_effect_modes {
                    return Err(Default::default());
                }
            }
            for (type_aid, skill_effect_modes) in effect_modes.iter() {
                // Overrides are kept only for skills present in the main container, and only while
                // there are any
                if !data.contains_key(type_aid) || !skill_effect_modes.has_overrides() {
                    return Err(Default::default());
                }
                skill_effect_modes.consistency_check(u_data)?;
            }
            Ok(())
        }
    }
}
