use super::accum::BreacherAccum;
use crate::{
    PValue, Value,
    nd::{NEffectBreacherOutputGetter, NEffectOutputGetter},
    rd::{REffect, REffectProjOpcSpec},
    stats::{StatCritOptions, StatTimeOptions},
    svc::{
        Calc, EffectSpec, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
        vast::stats::dmg::breacher::{
            conv::cseq_to_ticks,
            dps_volley,
            groups::{BreacherData, BreacherGroups},
        },
    },
    ud::UItemId,
};

pub(in crate::svc::vast::stats::dmg) struct AppliedBreacherAccum {
    // The value is damage against the projectee
    data: BreacherGroups<1>,
    crit_options: StatCritOptions,
    projectee_uid: UItemId,
    // Read when the first breacher is added
    projectee_hp: Option<PValue>,
}
impl AppliedBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new(crit_options: StatCritOptions, projectee_uid: UItemId) -> Self {
        Self {
            data: BreacherGroups::new(),
            crit_options,
            projectee_uid,
            projectee_hp: None,
        }
    }
}
impl BreacherAccum for AppliedBreacherAccum {
    type Dmg = PValue;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    ) {
        let (crit_options, projectee_uid) = (self.crit_options, self.projectee_uid);
        // Base output
        let Some(output) = ospec.base.get(ctx, calc, item_uid, effect, ()) else {
            return;
        };
        // Applied output against target HP
        let projectee_hp = *self.projectee_hp.get_or_insert_with(|| {
            PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().shield_capacity,
                Value::ZERO,
            )) + PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().armor_hp,
                Value::ZERO,
            )) + PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().hp,
                Value::ZERO,
            ))
        });
        let mut applied = output
            .get_instance()
            .absolute_max
            .min(output.get_instance().relative_max.into_pvalue() * projectee_hp);
        if applied == PValue::ZERO {
            return;
        }
        // Projection multiplication
        if let Some(proj_mult_getter) = ospec.proj_mult_chance {
            let proj_data =
                ctx.eff_projs
                    .get_or_make_proj_data(ctx.u_data, EffectSpec::new(item_uid, effect.rid), projectee_uid);
            applied *=
                proj_mult_getter.get_proj_mult(ctx, calc, item_uid, effect, projectee_uid, proj_data, crit_options);
            if applied == PValue::ZERO {
                return;
            }
        };
        // Resists
        if let Some(resist) = ospec.resist
            && let Some(resist_mult) = resist.get_mult_by_projection(ctx, calc, item_uid, projectee_uid)
        {
            applied *= resist_mult;
            if applied == PValue::ZERO {
                return;
            }
        }
        // Cycle sequence conversion
        let Some(ticks) = cseq_to_ticks(cseq, output) else {
            return;
        };
        self.data.add(BreacherData {
            values: [applied],
            ticks,
        });
    }
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (PValue, PValue) {
        let breachers = self.data.into_breachers();
        let ([dps], [volley]) = dps_volley::get_dps_and_volley(&breachers, time_options);
        (dps, volley)
    }
}
