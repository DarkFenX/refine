use crate::{
    rd::{RAttrId, REffectId},
    svc::{SvcCtx, calc::ItemAttrPostproc},
    util::DmgKinds,
};

/// Tank layer reactive hardener adapts resonances of. Hardeners of different kinds are simulated
/// independently from each other.
#[derive(Copy, Clone)]
pub(super) enum ReactiveKind {
    Shield,
    Armor,
}
impl ReactiveKind {
    pub(super) const ALL: [Self; std::mem::variant_count::<Self>()] = [Self::Shield, Self::Armor];

    pub(super) fn get_effect_rid(self, ctx: &SvcCtx) -> Option<REffectId> {
        match self {
            Self::Shield => ctx.ec().adaptive_shield_hardener,
            Self::Armor => ctx.ec().adaptive_armor_hardener,
        }
    }
    pub(super) fn get_duration_attr_rid(self, ctx: &SvcCtx) -> Option<RAttrId> {
        match self {
            Self::Shield => ctx.u_data.get_rd().get_rsh_duration_attr_rid(),
            Self::Armor => ctx.u_data.get_rd().get_rah_duration_attr_rid(),
        }
    }
    pub(super) fn get_reso_attr_rids(self, ctx: &SvcCtx) -> DmgKinds<Option<RAttrId>> {
        let attr_consts = ctx.ac();
        match self {
            Self::Shield => DmgKinds {
                em: attr_consts.shield_em_dmg_resonance,
                thermal: attr_consts.shield_therm_dmg_resonance,
                kinetic: attr_consts.shield_kin_dmg_resonance,
                explosive: attr_consts.shield_expl_dmg_resonance,
            },
            Self::Armor => DmgKinds {
                em: attr_consts.armor_em_dmg_resonance,
                thermal: attr_consts.armor_therm_dmg_resonance,
                kinetic: attr_consts.armor_kin_dmg_resonance,
                explosive: attr_consts.armor_expl_dmg_resonance,
            },
        }
    }
    pub(super) fn get_postprocs(self) -> DmgKinds<ItemAttrPostproc> {
        match self {
            Self::Shield => DmgKinds {
                em: ItemAttrPostproc::RshEm,
                thermal: ItemAttrPostproc::RshThermal,
                kinetic: ItemAttrPostproc::RshKinetic,
                explosive: ItemAttrPostproc::RshExplosive,
            },
            Self::Armor => DmgKinds {
                em: ItemAttrPostproc::RahEm,
                thermal: ItemAttrPostproc::RahThermal,
                kinetic: ItemAttrPostproc::RahKinetic,
                explosive: ItemAttrPostproc::RahExplosive,
            },
        }
    }
}
