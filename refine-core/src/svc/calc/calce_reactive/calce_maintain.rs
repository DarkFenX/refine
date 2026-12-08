use itertools::Itertools;

use crate::{
    ad::AAttrId,
    rd::REffectId,
    svc::{
        AttrSpec, SvcCtx,
        calc::{Calc, ItemAttrPostproc},
    },
    ud::{UFitId, UItem, UItemId},
};

impl Calc {
    pub(in crate::svc::calc) fn reactive_item_loaded(&mut self, ctx: &SvcCtx, item: &UItem) {
        if self.reactive.sim_running {
            return;
        }
        if let UItem::Ship(ship) = item {
            self.clear_fit_reactive_results(ctx, ship.get_fit_uid());
        }
    }
    pub(in crate::svc::calc) fn reactive_item_unloaded(&mut self, ctx: &SvcCtx, item: &UItem) {
        if self.reactive.sim_running {
            return;
        }
        if let UItem::Ship(ship) = item {
            self.clear_fit_reactive_results(ctx, ship.get_fit_uid());
        }
    }
    pub(in crate::svc::calc) fn reactive_effects_started(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        effect_rids: &[REffectId],
    ) {
        if self.reactive.sim_running {
            return;
        }
        if let UItem::Module(module) = item
            && let Some(rah_effect_rid) = ctx.ec().adaptive_armor_hardener
            && effect_rids.contains(&rah_effect_rid)
        {
            let fit_uid = module.get_fit_uid();
            // Clear sim data for other reactive hardeners on the same fit
            self.clear_fit_reactive_results(ctx, fit_uid);
            // Add sim data for reactive hardener being started
            self.reactive.resonances.insert(item_uid, None);
            self.reactive.by_fit.add_entry(fit_uid, item_uid);
            // Add postprocessors
            let attr_consts = ctx.ac();
            let item_attr_data = self.attrs.get_item_attr_data_mut(item_uid).unwrap();
            if let Some(em_attr_rid) = attr_consts.armor_em_dmg_resonance {
                item_attr_data.reg_postproc(em_attr_rid, ItemAttrPostproc::RahEm);
            }
            if let Some(therm_attr_rid) = attr_consts.armor_therm_dmg_resonance {
                item_attr_data.reg_postproc(therm_attr_rid, ItemAttrPostproc::RahThermal);
            }
            if let Some(kin_attr_rid) = attr_consts.armor_kin_dmg_resonance {
                item_attr_data.reg_postproc(kin_attr_rid, ItemAttrPostproc::RahKinetic);
            }
            if let Some(expl_attr_rid) = attr_consts.armor_expl_dmg_resonance {
                item_attr_data.reg_postproc(expl_attr_rid, ItemAttrPostproc::RahExplosive);
            }
        }
    }
    pub(in crate::svc::calc) fn reactive_effects_stopped(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        effect_rids: &[REffectId],
    ) {
        if self.reactive.sim_running {
            return;
        }
        if let UItem::Module(module) = item
            && let Some(rah_effect_rid) = ctx.ec().adaptive_armor_hardener
            && effect_rids.contains(&rah_effect_rid)
        {
            let fit_uid = module.get_fit_uid();
            // Remove postprocessors
            let attr_consts = ctx.ac();
            let item_attr_data = self.attrs.get_item_attr_data_mut(item_uid).unwrap();
            if let Some(em_attr_rid) = attr_consts.armor_em_dmg_resonance {
                item_attr_data.unreg_postproc(em_attr_rid);
            }
            if let Some(therm_attr_rid) = attr_consts.armor_therm_dmg_resonance {
                item_attr_data.unreg_postproc(therm_attr_rid);
            }
            if let Some(kin_attr_rid) = attr_consts.armor_kin_dmg_resonance {
                item_attr_data.unreg_postproc(kin_attr_rid);
            }
            if let Some(expl_attr_rid) = attr_consts.armor_expl_dmg_resonance {
                item_attr_data.unreg_postproc(expl_attr_rid);
            }
            // Remove sim data for reactive hardener being stopped
            self.reactive.resonances.remove(&item_uid);
            self.reactive.by_fit.remove_entry(fit_uid, &item_uid);
            // Clear sim data for other reactive hardeners on the same fit
            self.clear_fit_reactive_results(ctx, fit_uid);
        }
    }
    pub(in crate::svc::calc) fn reactive_attr_value_changed(&mut self, ctx: &SvcCtx, aspec: AttrSpec) {
        if self.reactive.sim_running {
            return;
        }
        // This is going to be called very often, no need to figure out if we need to clear results
        // if we have no reactive hardeners running
        if self.reactive.resonances.is_empty() {
            return;
        }
        let attr = ctx.u_data.r_data.get_attr_by_rid(aspec.attr_rid);
        match attr.aid {
            // Ship armor resonances and reactive hardener resonances
            AAttrId::ARMOR_EM_DMG_RESONANCE
            | AAttrId::ARMOR_THERM_DMG_RESONANCE
            | AAttrId::ARMOR_KIN_DMG_RESONANCE
            | AAttrId::ARMOR_EXPL_DMG_RESONANCE => match ctx.u_data.items.get(aspec.item_uid) {
                UItem::Ship(ship) => self.clear_fit_reactive_results(ctx, ship.get_fit_uid()),
                UItem::Module(module) if self.reactive.resonances.contains_key(&aspec.item_uid) => {
                    self.clear_fit_reactive_results(ctx, module.get_fit_uid());
                }
                _ => (),
            },
            // Ship breacher resistance
            AAttrId::BREACHER_POD_DMG_RESIST if let UItem::Ship(ship) = ctx.u_data.items.get(aspec.item_uid) => {
                self.clear_fit_reactive_results(ctx, ship.get_fit_uid());
            }
            // Reactive hardener shift amount
            AAttrId::RESIST_SHIFT_AMOUNT if self.reactive.resonances.contains_key(&aspec.item_uid) => {
                // Only modules should be registered in resonances container, and those are
                // guaranteed to have fit ID
                let fit_uid = ctx.u_data.items.get(aspec.item_uid).get_fit_uid().unwrap();
                self.clear_fit_reactive_results(ctx, fit_uid);
            }
            // Reactive hardener cycle duration
            _ if Some(aspec.attr_rid) == ctx.u_data.r_data.get_rah_duration_attr_rid()
                && self.reactive.resonances.contains_key(&aspec.item_uid) =>
            {
                // Only modules should be registered in resonances container, and those are
                // guaranteed to have fit ID
                let fit_uid = ctx.u_data.items.get(aspec.item_uid).get_fit_uid().unwrap();
                // Clear only for fits with 2+ reactive hardeners, since changing cycle duration of
                // the only one does not change sim results
                if self.reactive.by_fit.get(fit_uid).len() >= 2 {
                    self.clear_fit_reactive_results(ctx, fit_uid);
                }
            }
            // Ship HP - need to clear results since breacher DPS depends on those
            AAttrId::SHIELD_CAPACITY | AAttrId::ARMOR_HP | AAttrId::HP => {
                if let UItem::Ship(ship) = ctx.u_data.items.get(aspec.item_uid) {
                    let fit_uid = ship.get_fit_uid();
                    if ctx
                        .u_data
                        .get_fit_uid_reactive_incoming_dps_resolved(fit_uid)
                        .deals_breacher_dps()
                    {
                        self.clear_fit_reactive_results(ctx, fit_uid);
                    }
                }
            }
            _ => (),
        }
    }
    pub(in crate::svc::calc) fn reactive_fit_reactive_dps_profile_changed(&mut self, ctx: &SvcCtx, fit_uid: UFitId) {
        self.clear_fit_reactive_results(ctx, fit_uid);
    }
    // Private methods
    fn clear_fit_reactive_results(&mut self, ctx: &SvcCtx, fit_uid: UFitId) {
        let reactive_uids = self.reactive.by_fit.get(fit_uid).copied().collect_vec();
        for reactive_uid in reactive_uids {
            self.clear_reactive_result(ctx, reactive_uid);
        }
    }
    fn clear_reactive_result(&mut self, ctx: &SvcCtx, item_uid: UItemId) {
        if self.reactive.resonances.get_mut(&item_uid).unwrap().take().is_some() {
            let attr_consts = ctx.ac();
            self.force_oattr_postproc_recalc(ctx, item_uid, attr_consts.armor_em_dmg_resonance);
            self.force_oattr_postproc_recalc(ctx, item_uid, attr_consts.armor_therm_dmg_resonance);
            self.force_oattr_postproc_recalc(ctx, item_uid, attr_consts.armor_kin_dmg_resonance);
            self.force_oattr_postproc_recalc(ctx, item_uid, attr_consts.armor_expl_dmg_resonance);
        }
    }
}
