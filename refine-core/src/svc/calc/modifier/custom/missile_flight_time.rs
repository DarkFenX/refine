use smallvec::SmallVec;

use super::CalcCustomModStrength;
use crate::{
    Value,
    rd::{RAttrConsts, REffect},
    svc::{
        EffectSpec, SvcCtx,
        calc::{
            AffecteeFilter, AggrMode, Calc, CalcCustomModifier, CalcModInfoAffector, CalcOp, ItemModAffector, Location,
            ModStrength, ModifierKind, RawItemModifier, RawModBinding, RawModBody,
        },
    },
    ud::{UItem, UItemId, UUnifiedItemKey},
};

pub(super) fn make_rmod(
    attr_consts: &RAttrConsts,
    binding: RawModBinding,
    effect: &REffect,
) -> Option<RawItemModifier> {
    attr_consts.radius?;
    Some(RawItemModifier {
        affector: ItemModAffector {
            espec: binding.get_espec(effect),
            strength: ModStrength::Custom(CalcCustomModStrength {
                kind: CalcCustomModifier::MissileFlightTime,
                affector_attr_rid: Some(attr_consts.max_velocity?),
            }),
        },
        body: RawModBody {
            kind: ModifierKind::Local,
            op: CalcOp::ExtraAdd,
            aggr_mode: AggrMode::Stack,
            affectee_filter: AffecteeFilter::Direct(Location::Item),
            affectee_attr_rid: attr_consts.explosion_delay?,
            ..
        },
    })
}

pub(super) fn get_mod_val(calc: &mut Calc, ctx: &SvcCtx, espec: EffectSpec) -> Option<Value> {
    let ship_uid = ctx.u_data.get_item_fit_ship_uid(espec.item_uid)?;
    let missile_velocity = calc.get_item_oattr_odogma(ctx, espec.item_uid, ctx.ac().max_velocity)?;
    let ship_radius = ctx.u_data.items.get(ship_uid).get_direct_radius();
    // Missile flight time is stored in milliseconds
    let val = ship_radius / missile_velocity * Value::THOUSAND;
    if !val.is_finite() {
        return None;
    }
    // No need to register dependencies here, because missile velocity attribute is getting cleared
    // the regular modifier way, and ship radius is taken unmodified intentionally. Since it is
    // taken unmodified, it should stay as-is, and applied modification doesn't need to be cleared
    // up whenever modified value changes
    Some(val)
}

pub(super) fn get_affector_info(ctx: &SvcCtx, item_uid: UItemId) -> SmallVec<[CalcModInfoAffector; 1]> {
    let mut info = SmallVec::new();
    if let Some(ship_uid) = ctx.u_data.get_item_fit_ship_uid(item_uid)
        && let Some(max_velocity_rid) = ctx.ac().max_velocity
        && let Some(radius_rid) = ctx.ac().radius
    {
        info.extend([
            CalcModInfoAffector {
                item_ukey: UUnifiedItemKey::Item(item_uid),
                attr_rid: Some(max_velocity_rid),
            },
            // There is no dependency on modified ship radius, but we add it for informational
            // purposes nevertheless
            CalcModInfoAffector {
                item_ukey: UUnifiedItemKey::Item(ship_uid),
                attr_rid: Some(radius_rid),
            },
        ]);
    };
    info
}

pub(super) fn reacts_to_item_add_removal(changed_item: &UItem) -> bool {
    matches!(changed_item, UItem::Ship(..))
}

pub(super) fn revise_on_item_add_removal(ctx: &SvcCtx, affector_uid: UItemId, changed_item: &UItem) -> bool {
    match changed_item {
        UItem::Ship(changed_ship) => {
            Some(changed_ship.get_fit_uid()) == ctx.u_data.items.get(affector_uid).get_fit_uid()
        }
        _ => false,
    }
}
