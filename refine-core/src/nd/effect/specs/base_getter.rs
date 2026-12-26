use crate::{
    rd::REffect,
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView},
        output::Output,
    },
};

pub(crate) trait NEffectOutputGetter: Copy {
    type Instance: Copy;
    type XArgs: Copy;

    fn get<V>(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        effect: &REffect,
        xargs: Self::XArgs,
    ) -> Option<Output<Self::Instance>>
    where
        V: CalcItemView;
}
