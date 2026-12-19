use rc::{ItemCommon, Lender};

#[cfg(feature = "serde")]
use crate::ItemKind;
use crate::{
    Count, EffectId, EffectMode, FitId, InfCount, ItemId, ItemSpoolInfo, ItemTypeId, ModuleRack, ModuleState,
    OptionalReload, OrderedPos, Spool, TriStateField,
    info::{ChargeInfo, ItemInfoFull, ItemInfoMode, ItemMutationInfo, RangedProjInfo},
    util::OvrdMapLight,
};

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct ModuleInfo {
    pub id: ItemId,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub charge: Option<ChargeInfo>,
    #[cfg_attr(feature = "serde", serde(flatten, skip_serializing_if = "Option::is_none"))]
    pub partial: Option<ModuleInfoPartial>,
}

#[cfg_attr(feature = "serde", cfg_eval, serde_with::serde_as, derive(serde::Serialize))]
#[derive(Clone)]
pub struct ModuleInfoPartial {
    #[cfg(feature = "serde")]
    kind: ItemKind,
    pub type_id: ItemTypeId,
    pub fit_id: FitId,
    pub state: ModuleState,
    pub rack: ModuleRack,
    pub pos: OrderedPos,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub mutation: Option<ItemMutationInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "TriStateField::is_absent"))]
    pub charge_count: TriStateField<Count>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "TriStateField::is_absent"))]
    pub charged_cycles: TriStateField<InfCount>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub spool_override: Option<Spool>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub spool_effective: Option<ItemSpoolInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub optional_reload_override: Option<OptionalReload>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub optional_reload_effective: Option<OptionalReload>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub projs: Vec<RangedProjInfo>,
    #[cfg_attr(
        feature = "serde",
        serde_as(as = "serde_with::Map<_, _>"),
        serde(skip_serializing_if = "Vec::is_empty")
    )]
    pub effect_mode_overrides: Vec<(EffectId, EffectMode)>,
    #[cfg_attr(feature = "serde", serde(flatten, skip_serializing_if = "Option::is_none"))]
    pub full: Option<ItemInfoFull>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ModuleInfo {
    pub(in crate::info) fn from_core(
        core_module: &mut rc::Module,
        item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>,
    ) -> Self {
        let module_id = core_module.get_item_id();
        let module_info_mode = item_info_modes.get(&module_id);
        let charge_info = core_module
            .get_charge()
            .map(|mut core_charge| ChargeInfo::from_core(&mut core_charge, item_info_modes));
        let has_charge = charge_info.is_some();
        Self {
            id: module_id,
            charge: charge_info,
            partial: match module_info_mode {
                ItemInfoMode::Id => None,
                ItemInfoMode::Partial | ItemInfoMode::Full => {
                    let charge_count = match has_charge {
                        true => match core_module.get_charge_count() {
                            Some(charge_count) => TriStateField::Value(charge_count),
                            None => TriStateField::None,
                        },
                        false => TriStateField::Absent,
                    };
                    let charged_cycle_count = match has_charge {
                        true => match core_module.get_charged_cycle_count() {
                            Ok(charged_cycle_count) => TriStateField::Value(charged_cycle_count),
                            Err(..) => TriStateField::None,
                        },
                        false => TriStateField::Absent,
                    };
                    Some(ModuleInfoPartial {
                        #[cfg(feature = "serde")]
                        kind: ItemKind::Module,
                        type_id: core_module.get_type_id(),
                        fit_id: core_module.get_fit_id(),
                        state: core_module.get_state(),
                        rack: core_module.get_rack(),
                        pos: core_module.get_pos(),
                        mutation: core_module.get_mutation().map(ItemMutationInfo::try_from_core),
                        charge_count,
                        charged_cycles: charged_cycle_count,
                        spool_override: core_module.get_spool_override(),
                        spool_effective: core_module.get_spool_info_effective(),
                        optional_reload_override: core_module.get_optional_reload_override(),
                        optional_reload_effective: core_module.get_optional_reload_effective(),
                        projs: core_module
                            .iter_projs()
                            .map_into_iter(RangedProjInfo::from_core)
                            .collect(),
                        effect_mode_overrides: core_module.iter_effect_mode_overrides().collect(),
                        full: ItemInfoFull::try_from_core(core_module, module_info_mode),
                    })
                }
            },
        }
    }
}
