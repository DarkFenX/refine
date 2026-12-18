use crate::{
    rd::RSkill,
    svc::calc::SkillStrId,
    ud::UFitId,
    util::{DenseId, SDenseUnchecked},
};

/// Stores which skill strengths were used to calculate something.
///
/// Takes a role which is part of cached attribute values for normal items. For those, whenever one
/// is cleared, its dependents are also cleared. Here, to avoid (moderately expensive process of)
/// clearing dependents, we check for flag first as well.
#[derive(Clone)]
pub(in crate::svc::calc) struct SkillReads {
    data: SDenseUnchecked<UFitId, Vec<bool>>,
}
impl SkillReads {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            data: SDenseUnchecked::new(),
        }
    }
    // Modification methods
    pub(in crate::svc::calc) fn fit_added(&mut self, fit_uid: UFitId) {
        self.data.insert(fit_uid, Vec::new());
    }
    pub(in crate::svc::calc) fn fit_removed(&mut self, fit_uid: UFitId) {
        self.data.remove(fit_uid);
    }
    #[inline]
    pub(in crate::svc::calc) fn mark(&mut self, fit_uid: UFitId, str_id: SkillStrId) {
        let flags = self.data.get_mut(fit_uid);
        match flags.get_mut(str_id.index()) {
            Some(flag) => *flag = true,
            None => mark_grow(flags, str_id.index()),
        }
    }
    /// Takes marks of a skill away, and tells if it was marked.
    ///
    /// Has to be called only when everything the skill affects is going to be cleared.
    pub(in crate::svc::calc) fn take(&mut self, fit_uid: UFitId, skill: &RSkill) -> bool {
        let flags = self.data.get_mut(fit_uid);
        let end = flags.len().min(skill.rmod_strs.end as usize);
        let Some(skill_flags) = flags.get_mut(skill.rmod_strs.start as usize..end) else {
            return false;
        };
        let mut marked = false;
        for flag in skill_flags {
            marked |= std::mem::take(flag);
        }
        marked
    }
}

#[cold]
#[inline(never)]
fn mark_grow(flags: &mut Vec<bool>, index: usize) {
    flags.resize(index + 1, false);
    flags[index] = true;
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl SkillReads {
        pub(in crate::svc::calc) fn is_marked(&self, fit_uid: UFitId, skill: &RSkill) -> bool {
            let flags = self.data.get(fit_uid);
            let end = flags.len().min(skill.rmod_strs.end as usize);
            flags
                .get(skill.rmod_strs.start as usize..end)
                .is_some_and(|skill_flags| skill_flags.contains(&true))
        }
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { data } = self;
            // Every fit has to have its flags, and only fits can have them
            if data.iter().count() != u_data.fits.iter().count() {
                return Err(Default::default());
            }
            for (fit_uid, _) in data.iter() {
                fit_uid.consistency_check(u_data)?;
            }
            Ok(())
        }
    }
}
