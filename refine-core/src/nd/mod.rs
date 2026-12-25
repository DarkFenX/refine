//! ND stands for eNtity Data.
//!
//! This module is a place for almost all the hardcoded customizations applied to various EVE
//! entities, and entities derived from them. It should've been called customization data, but
//! prefix "C" is used by cacheable entities (the ones stored in adapted data cacher).

pub(crate) use attr::{N_ATTR_MAP, NAttr, NAttrRounding, NAttrRoundingMode};
pub(crate) use buff::{N_BUFF_MAP, NBuff};
pub(crate) use effect::{
    N_EFFECT_MAP, NEffect, NEffectBreacherAmount, NEffectBreacherOutputGetter, NEffectCharge, NEffectChargeDepl,
    NEffectChargeDeplChargeRate, NEffectChargeDeplCrystal, NEffectChargeLoc, NEffectChargeMultGetter, NEffectDmgKind,
    NEffectDmgKindGetter, NEffectDmgOutputGetter, NEffectDuration, NEffectEcm, NEffectEcmAmount, NEffectEcmChecker,
    NEffectEcmOutputGetter, NEffectGeneralOutputGetter, NEffectLocalOpcSpec, NEffectMining, NEffectMiningAmount,
    NEffectMiningChecker, NEffectMiningOutputGetter, NEffectMiningXargs, NEffectNeut, NEffectNeutChecker,
    NEffectNeutKind, NEffectOutputGetter, NEffectProjModSpec, NEffectProjMultGetter, NEffectProjOpcSpec,
    NEffectProjecteeFilter, NEffectResist, NEffectSpoolAttrs, NEffectTime,
};
pub(crate) use item::{N_ITEM_MAP, NItem};
pub(crate) use item_list::{N_ITEM_LIST_MAP, NItemList};

mod attr;
mod buff;
mod effect;
mod item;
mod item_list;
