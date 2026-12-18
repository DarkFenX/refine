use super::ctx_mod_shared::CtxModifierGen;
use crate::svc::calc::{CtxModKey, CtxModifier, RawItemModifier, RawModId};

/// Context modifier which is known to come from an item's effect.
pub(in crate::svc::calc) type CtxItemModifier = CtxModifierGen<RawItemModifier>;
impl CtxItemModifier {
    pub(in crate::svc::calc) fn get_ckey(&self, rmod_id: RawModId) -> CtxModKey {
        CtxModKey::Item(rmod_id, self.ctx)
    }
    #[inline(always)]
    pub(in crate::svc::calc) fn into_complete(self) -> CtxModifier {
        CtxModifier {
            rmod: self.rmod.into_complete(),
            ctx: self.ctx,
        }
    }
}
