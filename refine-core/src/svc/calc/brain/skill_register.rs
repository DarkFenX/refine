use crate::{
    SkillLevel,
    rd::RSkillId,
    ud::{UFitId, UFitSkill},
    util::SDenseDefault,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Register
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Stores what is needed to calculate something with skills of a fit.
///
/// Also tracks which skills were already used to calculate something, absent ones included. While a
/// skill was not used, changing it does not need to clear anything.
#[derive(Clone)]
pub(in crate::svc::calc) struct SkillRegister {
    data: SDenseDefault<UFitId, SDenseDefault<RSkillId, SkillEntry>>,
}
impl SkillRegister {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            data: SDenseDefault::new(SDenseDefault::new(SkillEntry {
                status: SkillStatus::Absent,
                is_used: false,
            })),
        }
    }
    // Query methods
    pub(in crate::svc::calc) fn get_status(&self, fit_uid: UFitId, skill_rid: RSkillId) -> SkillStatus {
        self.data.get(fit_uid).get(skill_rid).status
    }
    // Modification methods
    pub(in crate::svc::calc) fn fit_added(&mut self, fit_uid: UFitId) {
        self.data.grow_to(fit_uid);
    }
    pub(in crate::svc::calc) fn fit_removed(&mut self, fit_uid: UFitId) {
        self.data.take(fit_uid);
    }
    #[inline]
    pub(in crate::svc::calc) fn use_status(&mut self, fit_uid: UFitId, skill_rid: RSkillId) -> SkillStatus {
        let entry = self.data.get_mut(fit_uid).get_mut(skill_rid);
        entry.is_used = true;
        entry.status
    }
    /// Returns whether the skill was used to calculate something.
    ///
    /// The skill is considered as not used after that, so everything calculated with it has to be
    /// cleared.
    pub(in crate::svc::calc) fn set_status(
        &mut self,
        fit_uid: UFitId,
        skill_rid: RSkillId,
        status: SkillStatus,
    ) -> bool {
        let entry = self.data.get_mut(fit_uid).get_mut(skill_rid);
        entry.status = status;
        std::mem::take(&mut entry.is_used)
    }
}


////////////////////////////////////////////////////////////////////////////////////////////////////
// Auxiliary types
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
struct SkillEntry {
    status: SkillStatus,
    is_used: bool,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::calc) enum SkillStatus {
    Absent,
    /// Runs its default effects, strengths of its modifiers are known in advance.
    Plain(SkillLevel),
    /// Has non-default state or effect modes, everything has to be calculated.
    Special,
}
impl SkillStatus {
    pub(in crate::svc::calc) fn from_fit_skill(fit_skill: &UFitSkill) -> Self {
        match fit_skill.is_plain() {
            true => Self::Plain(fit_skill.level),
            false => Self::Special,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl SkillRegister {
        pub(in crate::svc::calc) fn is_used(&self, fit_uid: UFitId, skill_rid: RSkillId) -> bool {
            self.data.get(fit_uid).get(skill_rid).is_used
        }
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { data } = self;
            for (fit_uid, fit) in u_data.fits.iter() {
                for (type_aid, skill) in u_data.get_rd().iter_skills() {
                    let expected = match fit.skills.get(&type_aid) {
                        Some(fit_skill) => SkillStatus::from_fit_skill(fit_skill),
                        None => SkillStatus::Absent,
                    };
                    if self.get_status(fit_uid, skill.rid) != expected {
                        return Err(Default::default());
                    }
                }
            }
            // Fits which are not there have no skills
            for (fit_uid, fit_data) in data.iter() {
                if fit_data.iter().next().is_some() {
                    fit_uid.consistency_check(u_data)?;
                }
            }
            Ok(())
        }
    }
}
