use itertools::Itertools;

use crate::{
    Value,
    svc::{AttrSpec, SvcCtx, calc::Calc},
    ud::{UItemId, UUnifiedItemKey},
};

impl Calc {
    /// Get items which change an attribute, directly or through attributes of other items.
    ///
    /// Unlike public modification getter, they are not filtered out here when modification has
    /// neutral strength, or their modification is obscured later by something else.
    pub(in crate::svc) fn get_aspec_affector_uids(&mut self, ctx: &SvcCtx, aspec: AttrSpec) -> Vec<UItemId> {
        let mut affector_uids = Vec::new();
        self.fill_aspec_affector_uids(ctx, aspec, &mut Vec::new(), &mut affector_uids);
        affector_uids
    }
    // Returns whether there is anything what changes the attribute
    fn fill_aspec_affector_uids(
        &mut self,
        ctx: &SvcCtx,
        aspec: AttrSpec,
        known: &mut Vec<(AttrSpec, bool)>,
        affector_uids: &mut Vec<UItemId>,
    ) -> bool {
        if let Some((_, is_changed)) = known.iter().find(|(known_aspec, _)| *known_aspec == aspec) {
            return *is_changed;
        }
        let item = ctx.u_data.items.get(aspec.item_uid);
        if !item.is_loaded() {
            return false;
        }
        let position = known.len();
        known.push((aspec, false));
        let attr = ctx.u_data.get_rd().get_attr_by_rid(aspec.attr_rid);
        let mut is_changed = false;
        // Limits are attributes of the same item
        for limiter_attr_rid in [attr.min_attr_rid, attr.max_attr_rid].into_iter().flatten() {
            let limiter_aspec = AttrSpec::new(aspec.item_uid, limiter_attr_rid);
            is_changed |= self.fill_aspec_affector_uids(ctx, limiter_aspec, known, affector_uids);
        }
        let mut reuse_ckeys = self.reuse.ckeys.take();
        self.std
            .get_mods_for_affectee(&mut reuse_ckeys, aspec.item_uid, item, aspec.attr_rid, &ctx.u_data.fits);
        let rmods = (reuse_ckeys.iter())
            .map(|ckey| self.rmods.get_cmod(ctx.rmt(), ckey).rmod)
            .collect_vec();
        self.reuse.ckeys.put(reuse_ckeys);
        // Zero stays the same whatever it is multiplied by
        let is_always_zero = rmods.iter().all(|rmod| rmod.body.op.is_multiplicative())
            && self.calc_item_base_attr_value(ctx, aspec.item_uid, item, attr) == Value::ZERO;
        if !is_always_zero {
            for rmod in rmods {
                let Some(espec) = rmod.get_item_espec() else {
                    continue;
                };
                let mut is_strength_changed = false;
                for affector in rmod.get_affector_info(ctx) {
                    if let (UUnifiedItemKey::Item(item_uid), Some(attr_rid)) = (affector.item_ukey, affector.attr_rid) {
                        let affector_aspec = AttrSpec::new(item_uid, attr_rid);
                        is_strength_changed |= self.fill_aspec_affector_uids(ctx, affector_aspec, known, affector_uids);
                    }
                }
                // A modifier which does nothing could do something without others
                let strength = rmod.get_mod_val(self, ctx);
                if is_strength_changed || strength.is_some() && strength != rmod.body.op.get_neutral_value() {
                    affector_uids.push(espec.item_uid);
                    is_changed = true;
                }
            }
        }
        known[position].1 = is_changed;
        is_changed
    }
}
