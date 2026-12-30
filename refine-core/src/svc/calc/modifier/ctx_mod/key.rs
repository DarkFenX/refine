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
        svc::calc::{CtxModifier, registers::RawModStorage},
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
                // Skills do not register their modifiers
                Self::Skill(..) => Err(Default::default()),
            }
        }
    }
}
