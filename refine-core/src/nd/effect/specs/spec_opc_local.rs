use crate::{
    ad::AAttrId,
    nd::{NEffectChargeMultGetter, NEffectOutputGetter},
};

pub(crate) struct NEffectLocalOpcSpec<BG>
where
    BG: NEffectOutputGetter,
{
    pub(crate) base: BG,
    pub(crate) base_uncharged: Option<BG> = None, // Replaces base getter when charges ran out
    pub(crate) charge_mult: Option<NEffectChargeMultGetter> = None,
    pub(crate) limit_attr_id: Option<AAttrId> = None,
}
