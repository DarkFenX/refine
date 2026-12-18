use super::{
    breacher::{AppliedBreacherAccum, BreacherAccum, RegularBreacherAccum},
    shared::add_normal_dmg,
};
use crate::{
    PValue,
    stats::{
        StatCritOptions, StatDmg, StatDmgApplied, StatDmgEntry, StatDmgEntryApplied, StatItemChargeOptions,
        StatTimeOptions,
    },
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::stats::{
            StatCycleError, cycle_error::select_stat_cseqs, item_checks::check_autocharge_charge_drone_fighter_module,
        },
    },
    ud::UItemId,
    util::DmgKinds,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_dmg_raw(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        charge_options: StatItemChargeOptions,
    ) -> Result<StatDmg, IntStatItemError<StatCycleError>> {
        let mut dps_normal = DmgKinds::default();
        let mut volley_normal = DmgKinds::default();
        let mut breacher_accum = RegularBreacherAccum::new();
        Self::internal_get_stat_item_dmg_checked(
            cseq_cache,
            ctx,
            calc,
            &mut dps_normal,
            &mut volley_normal,
            &mut breacher_accum,
            item_uid,
            time_options,
            crit_options,
            charge_options,
            None,
        )?;
        let (dps_breacher, volley_breacher) = breacher_accum.get_dps_and_volley(time_options);
        Ok(StatDmg {
            dps: StatDmgEntry::from_dmgs(dps_normal, dps_breacher),
            volley: StatDmgEntry::from_dmgs(volley_normal, volley_breacher),
        })
    }
    pub(in crate::svc) fn get_stat_item_dmg_applied(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        charge_options: StatItemChargeOptions,
        projectee_uid: UItemId,
    ) -> Result<StatDmgApplied, IntStatItemError<StatCycleError>> {
        let mut dps_normal = DmgKinds::default();
        let mut volley_normal = DmgKinds::default();
        let mut breacher_accum = AppliedBreacherAccum::new(crit_options, projectee_uid);
        Self::internal_get_stat_item_dmg_checked(
            cseq_cache,
            ctx,
            calc,
            &mut dps_normal,
            &mut volley_normal,
            &mut breacher_accum,
            item_uid,
            time_options,
            crit_options,
            charge_options,
            Some(projectee_uid),
        )?;
        let (dps_breacher, volley_breacher) = breacher_accum.get_dps_and_volley(time_options);
        Ok(StatDmgApplied {
            dps: StatDmgEntryApplied::from_dmgs(dps_normal, dps_breacher),
            volley: StatDmgEntryApplied::from_dmgs(volley_normal, volley_breacher),
        })
    }
    fn internal_get_stat_item_dmg_checked<B>(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        dps_normal: &mut DmgKinds<PValue>,
        volley_normal: &mut DmgKinds<PValue>,
        breacher_accum: &mut B,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        charge_options: StatItemChargeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<(), IntStatItemError<StatCycleError>>
    where
        B: BreacherAccum,
    {
        check_autocharge_charge_drone_fighter_module(ctx.u_data, item_uid)?;
        let cycling_options = CyclingOptions::from_time_options(time_options);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options);
        let selected_cseqs = select_stat_cseqs(ctx, item_uid, cseq_map, |effect| {
            match (&effect.normal_dmg, &effect.breacher_dmg) {
                (None, None) => None,
                (normal_ospec, breacher_ospec) => Some((normal_ospec.as_ref(), breacher_ospec.as_ref())),
            }
        })?;
        for selected_cseq in selected_cseqs {
            let (normal_ospec, breacher_ospec) = selected_cseq.selected;
            if let Some(ospec) = normal_ospec {
                add_normal_dmg(
                    ctx,
                    calc,
                    dps_normal,
                    volley_normal,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    ospec,
                    time_options,
                    crit_options,
                    projectee_uid,
                );
            }
            if let Some(ospec) = breacher_ospec {
                breacher_accum.add(ctx, calc, item_uid, selected_cseq.effect, selected_cseq.cseq, ospec);
            }
        }
        if charge_options.is_enabled() {
            for charge_uid in ctx.u_data.items.get(item_uid).iter_charges() {
                let _ = Self::internal_get_stat_item_dmg_checked(
                    cseq_cache,
                    ctx,
                    calc,
                    dps_normal,
                    volley_normal,
                    breacher_accum,
                    charge_uid,
                    time_options,
                    crit_options,
                    StatItemChargeOptions::Exclude,
                    projectee_uid,
                );
            }
        }
        Ok(())
    }
}
