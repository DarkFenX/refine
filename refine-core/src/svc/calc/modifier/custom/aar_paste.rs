use smallvec::SmallVec;

use super::CalcCustomModStrength;
use crate::{
    Value,
    ad::AItemId,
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
    Some(RawItemModifier {
        affector: ItemModAffector {
            espec: binding.get_espec(effect),
            strength: ModStrength::Custom(CalcCustomModStrength {
                kind: CalcCustomModifier::AarPaste,
                affector_attr_rid: Some(attr_consts.charged_armor_dmg_mult?),
            }),
        },
        body: RawModBody {
            kind: ModifierKind::Local,
            op: CalcOp::ExtraMul,
            aggr_mode: AggrMode::Stack,
            affectee_filter: AffecteeFilter::Direct(Location::Item),
            affectee_attr_rid: attr_consts.armor_dmg_amount?,
            ..
        },
    })
}

pub(super) fn get_mod_val(calc: &mut Calc, ctx: &SvcCtx, espec: EffectSpec) -> Option<Value> {
    // Return multiplier only if everything could be fetched successfully
    if let Some(charge_uid) = ctx.u_data.items.get(espec.item_uid).get_charge_uid()
        && let AItemId::NANITE_REPAIR_PASTE = ctx.u_data.items.get(charge_uid).get_rendered_type_aid()
        && let Some(val) = calc.get_item_oattr_odogma(ctx, espec.item_uid, ctx.ac().charged_armor_dmg_mult)
    {
        return Some(val);
    }
    Some(Value::ONE)
}

pub(super) fn get_affector_info(ctx: &SvcCtx, item_uid: UItemId) -> SmallVec<[CalcModInfoAffector; 1]> {
    let mut info = SmallVec::new();
    if let Some(mult_attr_rid) = ctx.ac().charged_armor_dmg_mult {
        info.push(CalcModInfoAffector {
            item_ukey: UUnifiedItemKey::Item(item_uid),
            attr_rid: Some(mult_attr_rid),
        });
    }
    info
}

pub(super) fn reacts_to_item_add_removal(changed_item: &UItem) -> bool {
    matches!(changed_item, UItem::Charge(..))
}

pub(super) fn revise_on_item_add_removal(
    ctx: &SvcCtx,
    affector_uid: UItemId,
    changed_uid: UItemId,
    changed_item: &UItem,
) -> bool {
    match ctx.u_data.items.get(affector_uid).get_charge_uid() {
        Some(charge_uid) => {
            changed_uid == charge_uid && changed_item.get_rendered_type_aid() == AItemId::NANITE_REPAIR_PASTE
        }
        // Not chargeable item, or no charge on AAR -> not changing anything
        None => false,
    }
}
