use crate::{
    svc::calc::{ModContext, RawModId, RawModifier, SkillModTemplateId},
    ud::{UFitId, UItemId},
};

/// CtxModifier's identity, stored in registers to avoid storing full modifiers.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) enum CtxModKey {
    Item(RawModId, ModContext),
    Skill(SkillModTemplateId, UFitId),
}

#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct CtxModifier {
    pub(in crate::svc::calc) rmod: RawModifier,
    pub(in crate::svc::calc) ctx: ModContext,
}
impl CtxModifier {
    pub(in crate::svc::calc) fn new(rmod: RawModifier) -> Self {
        Self {
            rmod,
            ctx: ModContext::new(),
        }
    }
    pub(in crate::svc::calc) fn with_item(rmod: RawModifier, item_uid: UItemId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_item(item_uid),
        }
    }
    pub(in crate::svc::calc) fn with_fit(rmod: RawModifier, fit_uid: UFitId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_fit(fit_uid),
        }
    }
    pub(in crate::svc::calc) fn with_fit_item(rmod: RawModifier, fit_uid: UFitId, item_uid: UItemId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_fit_item(fit_uid, item_uid),
        }
    }
    pub(in crate::svc::calc) fn get_ckey(&self, rmod_id: RawModId) -> CtxModKey {
        CtxModKey::Item(rmod_id, self.ctx)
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
        svc::calc::{ModAffector, registers::RawModStorage},
        ud::UData,
    };

    impl CtxModKey {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData, rmods: &RawModStorage) -> DebugResult {
            let templates = u_data.r_data.get_rmod_templates();
            match *self {
                Self::Item(rmod_id, ctx) => {
                    rmod_id.consistency_check(u_data, rmods)?;
                    match rmods.try_get_rmod(templates, rmod_id) {
                        Some(rmod) => CtxModifier { rmod, ctx }.consistency_check(u_data),
                        None => Err(Default::default()),
                    }
                }
                Self::Skill(template_id, fit_uid) => {
                    fit_uid.consistency_check(u_data)?;
                    let Some(rmod) = templates.try_get_skill(template_id, fit_uid) else {
                        return Err(Default::default());
                    };
                    // Nothing is stored for modifiers of skills, so ones left in registers after
                    // their skill is gone are only seen here
                    let ModAffector::Skill(affector) = rmod.affector else {
                        return Err(Default::default());
                    };
                    if !u_data
                        .fits
                        .get(fit_uid)
                        .skills
                        .contains_type_id(&affector.strength.type_aid)
                    {
                        return Err(Default::default());
                    }
                    CtxModifier::with_fit(rmod, fit_uid).consistency_check(u_data)
                }
            }
        }
    }

    impl CtxModifier {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { rmod, ctx } = self;
            if let Some(fit_uid) = ctx.get_fit_uid() {
                fit_uid.consistency_check(u_data)?;
            }
            // Item modifier is applied to is not necessarily loaded (e.g. a module projected to a
            // non-loaded ship)
            if let Some(item_uid) = ctx.get_item_uid() {
                item_uid.consistency_check(u_data, false)?;
            }
            rmod.consistency_check(u_data)?;
            // A skill affects only items of its own fit
            if let ModAffector::Skill(affector) = rmod.affector
                && ctx.get_fit_uid() != Some(affector.fit_uid)
            {
                return Err(Default::default());
            }
            Ok(())
        }
    }
}
