use itertools::Itertools;

use crate::{
    OptionExt,
    ad::AItemId,
    sol::SolCore,
    svc::vast::val::ValKind,
    ud::{UFitId, UItemId, USkillKey, UUnifiedItemKey},
    util::RSet,
    val::{ValEnabled, ValOptions, ValOptionsSol},
};

/// Internal variant, with fit/item UIDs instead of external IDs
pub(crate) struct ValOptionsSolInt {
    pub(crate) options: ValOptionsInt,
    pub(crate) fit_uids: Vec<UFitId>,
}
impl ValOptionsSolInt {
    pub(crate) fn from_pub(pub_sol_opts: &ValOptionsSol, sol: &SolCore) -> Self {
        Self {
            options: ValOptionsInt::from_pub(&pub_sol_opts.options, sol),
            fit_uids: match &pub_sol_opts.fit_ids {
                Some(fit_ids) => fit_ids
                    .iter()
                    .filter_map(|fit_id| sol.u_data.fits.get_int_id_by_ext_id(fit_id))
                    .unique()
                    .collect(),
                None => sol.u_data.fits.keys().collect(),
            },
        }
    }
}

pub(crate) struct ValOptionsInt([ValOptionInt; std::mem::variant_count::<ValKind>()]);
impl ValOptionsInt {
    pub(crate) fn from_pub(pub_opts: &ValOptions, sol: &SolCore) -> Self {
        let default = match pub_opts.default {
            true => ValOptionInt::Enabled(ValOptionEnabledInt::new()),
            false => ValOptionInt::Disabled,
        };
        let mut int_opts = Self(std::array::from_fn(|_| default.clone()));
        for (opt_kind, opt_value) in pub_opts.overrides.iter() {
            int_opts.0[*opt_kind as usize] = ValOptionInt::from_pub(opt_value, sol);
        }
        int_opts
    }
    pub(in crate::svc::vast::val) fn get(&self, kind: ValKind) -> &ValOptionInt {
        &self.0[kind as usize]
    }
}

#[derive(Clone)]
pub(in crate::svc::vast::val) enum ValOptionInt {
    Enabled(ValOptionEnabledInt),
    Disabled,
}
impl ValOptionInt {
    fn from_pub(pub_opt: &OptionExt<ValEnabled>, sol: &SolCore) -> Self {
        match pub_opt {
            OptionExt::Disabled => Self::Disabled,
            OptionExt::Enabled => Self::Enabled(ValOptionEnabledInt::new()),
            OptionExt::EnabledExtended(pub_opt_enabled) => {
                let mut int_opt_enabled = ValOptionEnabledInt::new();
                for item_id in pub_opt_enabled.kfs.iter() {
                    match sol.u_data.items.get_ukey_by_id(item_id) {
                        Some(UUnifiedItemKey::Item(item_uid)) => {
                            int_opt_enabled.kfs_items.insert(item_uid);
                        }
                        Some(UUnifiedItemKey::Skill(skill_key)) => {
                            int_opt_enabled.kfs_skills.insert(skill_key);
                        }
                        None => (),
                    }
                }
                Self::Enabled(int_opt_enabled)
            }
        }
    }
}

#[derive(Clone)]
pub(in crate::svc::vast::val) struct ValOptionEnabledInt {
    pub(in crate::svc::vast::val) kfs_items: RSet<UItemId>,
    kfs_skills: RSet<USkillKey>,
}
impl ValOptionEnabledInt {
    fn new() -> Self {
        Self {
            kfs_items: RSet::new(),
            kfs_skills: RSet::new(),
        }
    }
    pub(in crate::svc::vast::val) fn is_skill_kf(&self, fit_uid: UFitId, type_aid: AItemId) -> bool {
        self.kfs_skills.contains(&USkillKey::new(fit_uid, type_aid))
    }
}
