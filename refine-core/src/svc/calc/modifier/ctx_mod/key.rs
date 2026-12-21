use crate::{
    svc::calc::{ModContext, RawModId, SkillModTemplateId},
    ud::UFitId,
};

/// CtxModifier's identity, stored in registers to avoid storing full modifiers.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) enum CtxModKey {
    Item(RawModId, ModContext),
    Skill(SkillModTemplateId, UFitId),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        svc::calc::{CtxModifier, ModAffector, registers::RawModStorage},
        ud::UData,
    };

    impl CtxModKey {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData, rmods: &RawModStorage) -> DebugResult {
            let templates = u_data.get_rd().get_rmod_templates();
            match *self {
                Self::Item(rmod_id, ctx) => {
                    rmod_id.consistency_check(u_data, rmods)?;
                    match rmods.try_get_rmod(templates, rmod_id) {
                        Some(rmod) => CtxModifier {
                            rmod: rmod.into_complete(),
                            ctx,
                        }
                        .consistency_check(u_data),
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
}
