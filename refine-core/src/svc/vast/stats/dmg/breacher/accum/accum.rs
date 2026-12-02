use crate::{
    nd::NEffectBreacherOutputGetter,
    rd::{REffect, REffectProjOpcSpec},
    stats::StatTimeOptions,
    svc::{
        Calc, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
    },
    ud::UItemId,
};

pub(in crate::svc::vast::stats::dmg) trait BreacherAccum {
    // Breacher part of a damage stat entry
    type Dmg;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    );
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (Self::Dmg, Self::Dmg);
}
