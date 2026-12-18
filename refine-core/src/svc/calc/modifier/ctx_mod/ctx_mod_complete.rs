use super::ctx_mod_shared::CtxModifierGen;
use crate::svc::calc::RawModifier;

pub(in crate::svc::calc) type CtxModifier = CtxModifierGen<RawModifier>;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, svc::calc::ModAffector, ud::UData};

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
