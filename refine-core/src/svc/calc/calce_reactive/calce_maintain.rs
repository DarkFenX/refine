use itertools::Itertools;

use super::kind::ReactiveKind;
use crate::{
    ad::AAttrId,
    rd::REffectId,
    svc::{AttrSpec, SvcCtx, calc::Calc},
    ud::{UFitId, UItem, UItemId},
};

impl Calc {
    pub(in crate::svc::calc) fn reactive_item_loaded(&mut self, ctx: &SvcCtx, item: &UItem) {
        if let UItem::Ship(ship) = item {
            self.clear_fit_reactive_results_all_kinds(ctx, ship.get_fit_uid());
        }
    }
    pub(in crate::svc::calc) fn reactive_item_unloaded(&mut self, ctx: &SvcCtx, item: &UItem) {
        if let UItem::Ship(ship) = item {
            self.clear_fit_reactive_results_all_kinds(ctx, ship.get_fit_uid());
        }
    }
    pub(in crate::svc::calc) fn reactive_effects_started(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        effect_rids: &[REffectId],
    ) {
        let UItem::Module(module) = item else {
            return;
        };
        for kind in ReactiveKind::ALL {
            if self.reactive.get_kind_data(kind).sim_running {
                continue;
            }
            if let Some(effect_rid) = kind.get_effect_rid(ctx)
                && effect_rids.contains(&effect_rid)
            {
                let fit_uid = module.get_fit_uid();
                // Clear sim data for other reactive hardeners of the kind on the same fit
                self.clear_fit_reactive_results(ctx, kind, fit_uid);
                // Add sim data for reactive hardener being started
                let kind_data = self.reactive.get_kind_data_mut(kind);
                kind_data.resonances.insert(item_uid, None);
                kind_data.by_fit.add_entry(fit_uid, item_uid);
                // Add postprocessors
                self.attrs.separate_from_twins(item_uid);
                let reso_attr_rids = kind.get_reso_attr_rids(ctx);
                let postprocs = kind.get_postprocs();
                let item_attr_data = self.attrs.get_item_attr_data_mut(item_uid).unwrap();
                if let Some(em_attr_rid) = reso_attr_rids.em {
                    item_attr_data.reg_postproc(em_attr_rid, postprocs.em);
                }
                if let Some(therm_attr_rid) = reso_attr_rids.thermal {
                    item_attr_data.reg_postproc(therm_attr_rid, postprocs.thermal);
                }
                if let Some(kin_attr_rid) = reso_attr_rids.kinetic {
                    item_attr_data.reg_postproc(kin_attr_rid, postprocs.kinetic);
                }
                if let Some(expl_attr_rid) = reso_attr_rids.explosive {
                    item_attr_data.reg_postproc(expl_attr_rid, postprocs.explosive);
                }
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
        let UItem::Module(module) = item else {
            return;
        };
        for kind in ReactiveKind::ALL {
            if self.reactive.get_kind_data(kind).sim_running {
                continue;
            }
            if let Some(effect_rid) = kind.get_effect_rid(ctx)
                && effect_rids.contains(&effect_rid)
            {
                let fit_uid = module.get_fit_uid();
                // Remove postprocessors
                let reso_attr_rids = kind.get_reso_attr_rids(ctx);
                let item_attr_data = self.attrs.get_item_attr_data_mut(item_uid).unwrap();
                if let Some(em_attr_rid) = reso_attr_rids.em {
                    item_attr_data.unreg_postproc(em_attr_rid);
                }
                if let Some(therm_attr_rid) = reso_attr_rids.thermal {
                    item_attr_data.unreg_postproc(therm_attr_rid);
                }
                if let Some(kin_attr_rid) = reso_attr_rids.kinetic {
                    item_attr_data.unreg_postproc(kin_attr_rid);
                }
                if let Some(expl_attr_rid) = reso_attr_rids.explosive {
                    item_attr_data.unreg_postproc(expl_attr_rid);
                }
                // Remove sim data for reactive hardener being stopped
                let kind_data = self.reactive.get_kind_data_mut(kind);
                kind_data.resonances.remove(&item_uid);
                kind_data.by_fit.remove_entry(fit_uid, &item_uid);
                // Clear sim data for other reactive hardeners of the kind on the same fit
                self.clear_fit_reactive_results(ctx, kind, fit_uid);
            }
        }
    }
    pub(in crate::svc::calc) fn reactive_attr_value_changed(&mut self, ctx: &SvcCtx, aspec: AttrSpec) {
        // This is going to be called very often, no need to figure out if we need to clear results
        // if we have no reactive hardeners running
        if !self.reactive.has_clearable_results() {
            return;
        }
        let attr = ctx.u_data.get_rd().get_attr_by_rid(aspec.attr_rid);
        match attr.aid {
            // Ship shield resonances and RSH resonances
            AAttrId::SHIELD_EM_DMG_RESONANCE
            | AAttrId::SHIELD_THERM_DMG_RESONANCE
            | AAttrId::SHIELD_KIN_DMG_RESONANCE
            | AAttrId::SHIELD_EXPL_DMG_RESONANCE => {
                self.reactive_resonance_changed(ctx, ReactiveKind::Shield, aspec.item_uid);
            }
            // Ship armor resonances and RAH resonances
            AAttrId::ARMOR_EM_DMG_RESONANCE
            | AAttrId::ARMOR_THERM_DMG_RESONANCE
            | AAttrId::ARMOR_KIN_DMG_RESONANCE
            | AAttrId::ARMOR_EXPL_DMG_RESONANCE => {
                self.reactive_resonance_changed(ctx, ReactiveKind::Armor, aspec.item_uid);
            }
            // Ship breacher resistance
            AAttrId::BREACHER_POD_DMG_RESIST if let UItem::Ship(ship) = ctx.u_data.items.get(aspec.item_uid) => {
                self.clear_fit_reactive_results_all_kinds(ctx, ship.get_fit_uid());
            }
            // Reactive hardener shift amount
            AAttrId::RESIST_SHIFT_AMOUNT => {
                for kind in ReactiveKind::ALL {
                    if self
                        .reactive
                        .get_kind_data(kind)
                        .resonances
                        .contains_key(&aspec.item_uid)
                    {
                        // Only modules should be registered in resonances container, and those are
                        // guaranteed to have fit ID
                        let fit_uid = ctx.u_data.items.get(aspec.item_uid).get_fit_uid().unwrap();
                        self.clear_fit_reactive_results(ctx, kind, fit_uid);
                    }
                }
            }
            // Ship HP - need to clear results since breacher DPS depends on those
            AAttrId::SHIELD_CAPACITY | AAttrId::ARMOR_HP | AAttrId::HP
                if let UItem::Ship(ship) = ctx.u_data.items.get(aspec.item_uid) =>
            {
                let fit_uid = ship.get_fit_uid();
                if ctx
                    .u_data
                    .get_fit_uid_reactive_incoming_dps_resolved(fit_uid)
                    .deals_breacher_dps()
                {
                    self.clear_fit_reactive_results_all_kinds(ctx, fit_uid);
                }
            }
            // Reactive hardener cycle duration
            _ => {
                for kind in ReactiveKind::ALL {
                    if Some(aspec.attr_rid) == kind.get_duration_attr_rid(ctx)
                        && self
                            .reactive
                            .get_kind_data(kind)
                            .resonances
                            .contains_key(&aspec.item_uid)
                    {
                        // Only modules should be registered in resonances container, and those are
                        // guaranteed to have fit ID
                        let fit_uid = ctx.u_data.items.get(aspec.item_uid).get_fit_uid().unwrap();
                        // Clear only for fits with 2+ reactive hardeners of the kind, since
                        // changing cycle duration of the only one does not change sim results
                        if self.reactive.get_kind_data(kind).by_fit.get(fit_uid).len() >= 2 {
                            self.clear_fit_reactive_results(ctx, kind, fit_uid);
                        }
                    }
                }
            }
        }
    }
    pub(in crate::svc::calc) fn reactive_fit_reactive_dps_profile_changed(&mut self, ctx: &SvcCtx, fit_uid: UFitId) {
        self.clear_fit_reactive_results_all_kinds(ctx, fit_uid);
    }
    // Private methods
    fn reactive_resonance_changed(&mut self, ctx: &SvcCtx, kind: ReactiveKind, item_uid: UItemId) {
        match ctx.u_data.items.get(item_uid) {
            UItem::Ship(ship) => self.clear_fit_reactive_results(ctx, kind, ship.get_fit_uid()),
            UItem::Module(module) if self.reactive.get_kind_data(kind).resonances.contains_key(&item_uid) => {
                self.clear_fit_reactive_results(ctx, kind, module.get_fit_uid());
            }
            _ => (),
        }
    }
    fn clear_fit_reactive_results_all_kinds(&mut self, ctx: &SvcCtx, fit_uid: UFitId) {
        for kind in ReactiveKind::ALL {
            self.clear_fit_reactive_results(ctx, kind, fit_uid);
        }
    }
    fn clear_fit_reactive_results(&mut self, ctx: &SvcCtx, kind: ReactiveKind, fit_uid: UFitId) {
        let kind_data = self.reactive.get_kind_data(kind);
        // Running simulation manages results of its kind on its own, and changes it makes are not a
        // reason to clear them
        if kind_data.sim_running {
            return;
        }
        let item_uids = kind_data.by_fit.get(fit_uid).copied().collect_vec();
        for item_uid in item_uids {
            self.clear_reactive_result(ctx, kind, item_uid);
        }
    }
    fn clear_reactive_result(&mut self, ctx: &SvcCtx, kind: ReactiveKind, item_uid: UItemId) {
        let kind_data = self.reactive.get_kind_data_mut(kind);
        if kind_data.resonances.get_mut(&item_uid).unwrap().take().is_some() {
            let reso_attr_rids = kind.get_reso_attr_rids(ctx);
            self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.em);
            self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.thermal);
            self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.kinetic);
            self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.explosive);
        }
    }
}
