use crate::{
    Value,
    svc::{
        AttrSpec,
        calc::{
            SkillRegister,
            calce_reactive::ReactiveSim,
            misc::{AttrValData, CalcReuse},
            registers::{BuffRegister, DependencyRegister, RawModStorage, RevisionRegister, StandardRegister},
        },
    },
    util::RMap,
};

#[derive(Clone)]
pub(crate) struct Calc {
    pub(in crate::svc::calc) reuse: CalcReuse,
    pub(in crate::svc::calc) attrs: AttrValData,
    pub(in crate::svc::calc) overrides: RMap<AttrSpec, Value>,
    pub(in crate::svc::calc) rmods: RawModStorage,
    pub(in crate::svc::calc) std: StandardRegister,
    pub(in crate::svc::calc) buffs: BuffRegister,
    pub(in crate::svc::calc) deps: DependencyRegister,
    pub(in crate::svc::calc) revs: RevisionRegister,
    pub(in crate::svc::calc) reactive: ReactiveSim,
    pub(in crate::svc::calc) skills: SkillRegister,
}
impl Calc {
    pub(in crate::svc) fn new() -> Self {
        Self {
            reuse: CalcReuse::default(),
            attrs: AttrValData::new(),
            overrides: RMap::new(),
            rmods: RawModStorage::new(),
            std: StandardRegister::new(),
            buffs: BuffRegister::new(),
            deps: DependencyRegister::new(),
            revs: RevisionRegister::new(),
            reactive: ReactiveSim::new(),
            skills: SkillRegister::new(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        PValue, Value,
        dbg::DebugResult,
        svc::{
            SvcCtx,
            calc::{CalcAttrVals, CtxModifier},
        },
        ud::UData,
    };

    impl Calc {
        pub(in crate::svc) fn consistency_check(&self, ctx: &SvcCtx) -> DebugResult {
            let u_data = ctx.u_data;
            let Self {
                attrs,
                overrides,
                rmods,
                std,
                buffs,
                deps,
                revs,
                reactive,
                skills,
                // Scratch containers
                reuse: _,
            } = self;
            attrs.consistency_check(u_data)?;
            // Overrides go away with their items
            for (aspec, _) in overrides.iter() {
                aspec.consistency_check(u_data, true)?;
            }
            rmods.consistency_check(u_data)?;
            std.consistency_check(u_data, rmods)?;
            buffs.consistency_check(u_data, rmods)?;
            deps.consistency_check(u_data)?;
            revs.consistency_check(u_data, rmods)?;
            reactive.consistency_check(u_data)?;
            skills.consistency_check(u_data)?;
            self.rmods_source_consistency_check(u_data)?;
            self.unused_skills_cross_check(ctx)?;
            self.twins_cross_check(ctx)?;
            Ok(())
        }
        // Modifiers registered for an effect have to be the ones the effect generates from current
        // data, otherwise they were generated from some other data
        fn rmods_source_consistency_check(&self, u_data: &UData) -> DebugResult {
            let mut generated_rmods = Vec::new();
            for (espec, rmods) in self.rmods.iter_by_espec() {
                let item = u_data.items.get(espec.item_uid);
                let effect = u_data.get_rd().get_effect_by_rid(espec.effect_rid);
                generated_rmods.clear();
                self.generate_mods_for_effect(&mut generated_rmods, u_data, espec.item_uid, item, effect);
                for rmod in rmods {
                    // Modifiers of partially defined buffs depend on attribute values, and are not
                    // generated here
                    if rmod.body.buff_type_attr_rid.is_some() {
                        continue;
                    }
                    // Not every generated modifier gets registered
                    match generated_rmods.iter().position(|v| v == rmod) {
                        Some(idx) => {
                            generated_rmods.swap_remove(idx);
                        }
                        None => return Err(Default::default()),
                    }
                }
            }
            Ok(())
        }
        // While a skill is not marked as used, no calculated value can depend on it, even if the
        // skill is absent: its addition or level change clears nothing
        fn unused_skills_cross_check(&self, ctx: &SvcCtx) -> DebugResult {
            let mut affectee_uids = Vec::new();
            for fit_uid in ctx.u_data.fits.keys() {
                for (_, skill) in ctx.u_data.get_rd().iter_skills() {
                    if self.skills.is_used(fit_uid, skill.rid) {
                        continue;
                    }
                    for skill_effect in skill.effects.iter().filter(|effect| effect.runs_by_default) {
                        for (_, rmod) in ctx.rmt().iter_skill_effect(skill_effect, fit_uid) {
                            let cmod = CtxModifier::with_fit(rmod, fit_uid);
                            self.std.fill_affectees(&mut affectee_uids, ctx, &cmod);
                            for &affectee_uid in affectee_uids.iter() {
                                let has_value = self
                                    .attrs
                                    .get_item_attr_data(affectee_uid)
                                    .is_some_and(|v| v.has_value(cmod.rmod.body.affectee_attr_rid));
                                if has_value {
                                    return Err(Default::default());
                                }
                            }
                        }
                    }
                }
            }
            Ok(())
        }
        // Every twin has to get the shared values when they are calculated for it alone; this
        // catches calculator rules which twin keys do not follow. Calculation fills caches, so it
        // is done on a copy, made only when there are twins
        pub(in crate::svc::calc) fn twins_cross_check(&self, ctx: &SvcCtx) -> DebugResult {
            let mut calc_copy = None;
            for twin_uids in self.attrs.iter_twin_uids() {
                if twin_uids.len() < 2 {
                    continue;
                }
                let calc_copy = calc_copy.get_or_insert_with(|| self.clone());
                let item_attr_data = self.attrs.get_item_attr_data(twin_uids[0]).unwrap();
                for (attr_rid, attr_entry) in item_attr_data.iter() {
                    let Some(shared_cval) = attr_entry.value else {
                        continue;
                    };
                    for &twin_uid in twin_uids {
                        let twin_cval = calc_copy.calc_item_attr_val(ctx, twin_uid, attr_rid, |_| true);
                        if !are_cvals_close(shared_cval, twin_cval) {
                            return Err(Default::default());
                        }
                    }
                }
            }
            Ok(())
        }
    }
    // Modifiers of twins can be applied in another order, which changes the last bits
    fn are_cvals_close(cval1: CalcAttrVals, cval2: CalcAttrVals) -> bool {
        let is_close = |v1: Value, v2: Value| {
            v1 == v2 || v1.approx_eq(v2, PValue::from_f64_unchecked(1e-9), PValue::FLOAT_TOLERANCE)
        };
        is_close(cval1.base.into_value(), cval2.base.into_value())
            && is_close(cval1.modified_l1, cval2.modified_l1)
            && is_close(cval1.modified_l2, cval2.modified_l2)
    }
}
