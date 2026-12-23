use crate::{
    Value,
    svc::{
        AttrSpec, EffectSpec, SvcCtx,
        calc::{Calc, CalcOp, ModSource},
        err::UItemLoadedError,
    },
};

impl Calc {
    /// Get affector effect, operator and strength of every modifier which comes from an item and
    /// affects an item's attribute.
    ///
    /// Modifiers are returned as they are registered, without evaluating how they combine.
    pub(in crate::svc) fn iter_aspec_mods_op_str(
        &mut self,
        ctx: &SvcCtx,
        aspec: AttrSpec,
    ) -> Result<impl ExactSizeIterator<Item = (EffectSpec, CalcOp, Value)> + use<>, UItemLoadedError> {
        let item = ctx.u_data.items.get(aspec.item_uid);
        if !item.is_loaded() {
            return Err(UItemLoadedError {
                item_uid: aspec.item_uid,
            });
        }
        let mut reuse_ckeys = self.reuse.ckeys.take();
        self.std
            .get_mods_for_affectee(&mut reuse_ckeys, aspec.item_uid, item, aspec.attr_rid, &ctx.u_data.fits);
        let mut mods = Vec::with_capacity(reuse_ckeys.len());
        for ckey in reuse_ckeys.iter() {
            let rmod = self.rmods.get_cmod(ctx.rmt(), ckey).rmod;
            if let ModSource::Item(affector_espec) = rmod.get_source()
                && let Some(strength) = rmod.get_mod_val(self, ctx)
            {
                mods.push((affector_espec, rmod.body.op, strength));
            }
        }
        self.reuse.ckeys.put(reuse_ckeys);
        Ok(mods.into_iter())
    }
}
