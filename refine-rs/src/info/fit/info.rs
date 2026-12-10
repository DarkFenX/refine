use rc::Lender;

use crate::{
    DpsProfile, FitId, FitSecStatus, FleetId, ItemId, ModuleRack,
    info::{
        BoosterInfo, CharacterInfo, DroneInfo, FighterInfo, FitInfoMode, FwEffectInfo, ImplantInfo, ItemInfoMode,
        ModuleInfo, RigInfo, ServiceInfo, ShipInfo, SkillInfo, StanceInfo, SubsystemInfo,
    },
    util::OvrdMapLight,
};

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct FitInfo {
    pub id: FitId,
    #[cfg_attr(feature = "serde", serde(flatten, skip_serializing_if = "Option::is_none"))]
    pub full: Option<FitInfoFull>,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct FitInfoFull {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub fleet_id: Option<FleetId>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub character: Option<CharacterInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub skills: Vec<SkillInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub implants: Vec<ImplantInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub boosters: Vec<BoosterInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ship: Option<ShipInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub stance: Option<StanceInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub subsystems: Vec<SubsystemInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ModuleRacks::is_empty"))]
    pub modules: ModuleRacks,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub rigs: Vec<Option<RigInfo>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub services: Vec<Option<ServiceInfo>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub drones: Vec<DroneInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub fighters: Vec<FighterInfo>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub fw_effects: Vec<FwEffectInfo>,
    pub sec_status: FitSecStatus,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub reactive_incoming_dps: Option<DpsProfile>,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct ModuleRacks {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub high: Vec<Option<ModuleInfo>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub mid: Vec<Option<ModuleInfo>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub low: Vec<Option<ModuleInfo>>,
}
impl ModuleRacks {
    pub fn is_empty(&self) -> bool {
        let Self { high, mid, low } = self;
        high.is_empty() && mid.is_empty() && low.is_empty()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitInfo {
    pub(in crate::info) fn from_core(
        core_fit: &mut rc::Fit,
        fit_info_modes: &OvrdMapLight<FitId, FitInfoMode>,
        item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>,
    ) -> Self {
        let fit_id = core_fit.get_fit_id();
        let fit_info_mode = fit_info_modes.get(&fit_id);
        Self {
            id: fit_id,
            full: match fit_info_mode {
                FitInfoMode::Id => None,
                FitInfoMode::Full => Some(FitInfoFull {
                    fleet_id: core_fit.get_fleet_id(),
                    character: core_fit
                        .get_character()
                        .map(|mut core_character| CharacterInfo::from_core(&mut core_character, item_info_modes)),
                    skills: core_fit
                        .iter_skills()
                        .map_into_iter(|mut core_skill| SkillInfo::from_core(&mut core_skill, item_info_modes))
                        .collect(),
                    implants: core_fit
                        .iter_implants()
                        .map_into_iter(|mut core_implant| ImplantInfo::from_core(&mut core_implant, item_info_modes))
                        .collect(),
                    boosters: core_fit
                        .iter_boosters()
                        .map_into_iter(|mut core_booster| BoosterInfo::from_core(&mut core_booster, item_info_modes))
                        .collect(),
                    ship: core_fit
                        .get_ship()
                        .map(|mut core_ship| ShipInfo::from_core(&mut core_ship, item_info_modes)),
                    stance: core_fit
                        .get_stance()
                        .map(|mut core_stance| StanceInfo::from_core(&mut core_stance, item_info_modes)),
                    subsystems: core_fit
                        .iter_subsystems()
                        .map_into_iter(|mut core_subsystem| {
                            SubsystemInfo::from_core(&mut core_subsystem, item_info_modes)
                        })
                        .collect(),
                    modules: ModuleRacks::from_core(core_fit, item_info_modes),
                    rigs: rigs_from_core(core_fit, item_info_modes),
                    services: services_from_core(core_fit, item_info_modes),
                    drones: core_fit
                        .iter_drones()
                        .map_into_iter(|mut core_drone| DroneInfo::from_core(&mut core_drone, item_info_modes))
                        .collect(),
                    fighters: core_fit
                        .iter_fighters()
                        .map_into_iter(|mut core_fighter| FighterInfo::from_core(&mut core_fighter, item_info_modes))
                        .collect(),
                    fw_effects: core_fit
                        .iter_fw_effects()
                        .map_into_iter(|mut core_fw_effect| {
                            FwEffectInfo::from_core(&mut core_fw_effect, item_info_modes)
                        })
                        .collect(),
                    sec_status: core_fit.get_sec_status(),
                    reactive_incoming_dps: core_fit.get_reactive_incoming_dps(),
                }),
            },
        }
    }
}

impl ModuleRacks {
    fn from_core(core_fit: &mut rc::Fit, item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>) -> Self {
        Self {
            high: module_rack_from_core(core_fit, ModuleRack::High, item_info_modes),
            mid: module_rack_from_core(core_fit, ModuleRack::Mid, item_info_modes),
            low: module_rack_from_core(core_fit, ModuleRack::Low, item_info_modes),
        }
    }
}
// Items of a rack come ordered by position, so free positions are filled up before each of them
fn module_rack_from_core(
    core_fit: &mut rc::Fit,
    rack: ModuleRack,
    item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>,
) -> Vec<Option<ModuleInfo>> {
    let mut module_infos = Vec::new();
    core_fit.iter_modules(rack).for_each(|mut core_module| {
        let pos = core_module.get_pos().into_usize();
        module_infos.resize_with(pos, || None);
        module_infos.push(Some(ModuleInfo::from_core(&mut core_module, item_info_modes)));
    });
    module_infos
}

fn rigs_from_core(
    core_fit: &mut rc::Fit,
    item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>,
) -> Vec<Option<RigInfo>> {
    let mut rig_infos = Vec::new();
    core_fit.iter_rigs().for_each(|mut core_rig| {
        let pos = core_rig.get_pos().into_usize();
        rig_infos.resize_with(pos, || None);
        rig_infos.push(Some(RigInfo::from_core(&mut core_rig, item_info_modes)));
    });
    rig_infos
}

fn services_from_core(
    core_fit: &mut rc::Fit,
    item_info_modes: &OvrdMapLight<ItemId, ItemInfoMode>,
) -> Vec<Option<ServiceInfo>> {
    let mut service_infos = Vec::new();
    core_fit.iter_services().for_each(|mut core_service| {
        let pos = core_service.get_pos().into_usize();
        service_infos.resize_with(pos, || None);
        service_infos.push(Some(ServiceInfo::from_core(&mut core_service, item_info_modes)));
    });
    service_infos
}
