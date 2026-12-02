use super::accum::BreacherAccum;
use crate::{
    nd::{NEffectBreacherOutputGetter, NEffectOutputGetter},
    rd::{REffect, REffectProjOpcSpec},
    stats::{StatDmgEntryBreacher, StatTimeOptions},
    svc::{
        Calc, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
        vast::stats::dmg::breacher::{
            conv::cseq_to_ticks,
            dps_volley,
            groups::{BreacherData, BreacherGroups},
        },
    },
    ud::UItemId,
};

pub(in crate::svc::vast::stats::dmg) struct RegularBreacherAccum {
    // Values are absolute and relative limits
    data: BreacherGroups<2>,
}
impl RegularBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new() -> Self {
        Self {
            data: BreacherGroups::new(),
        }
    }
}
impl BreacherAccum for RegularBreacherAccum {
    type Dmg = StatDmgEntryBreacher;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    ) {
        // Base output
        let Some(output) = ospec.base.get(ctx, calc, item_uid, effect, ()) else {
            return;
        };
        // Cycle sequence conversion
        let Some(ticks) = cseq_to_ticks(cseq, output) else {
            return;
        };
        self.data.add(BreacherData {
            values: [
                output.get_instance().absolute_max,
                output.get_instance().relative_max.into_pvalue(),
            ],
            ticks,
        });
    }
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (StatDmgEntryBreacher, StatDmgEntryBreacher) {
        let breachers = self.data.into_breachers();
        let ([dps_abs, dps_rel], [volley_abs, volley_rel]) = dps_volley::get_dps_and_volley(&breachers, time_options);
        (
            StatDmgEntryBreacher {
                absolute_max: dps_abs,
                relative_max: dps_rel,
            },
            StatDmgEntryBreacher {
                absolute_max: volley_abs,
                relative_max: volley_rel,
            },
        )
    }
}
