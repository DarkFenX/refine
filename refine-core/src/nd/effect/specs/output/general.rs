use crate::{
    PValue, Value,
    nd::NEffectOutputGetter,
    rd::{RAttrId, REffect},
    svc::{
        SvcCtx,
        calc::{Calc, ModSource},
        funcs,
        output::{Output, OutputSimple},
    },
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter - to avoid excessive monomorphization, all the getters which produce PValue are aggregated
// into single enum
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) enum NEffectGeneralOutputGetter {
    CapConsumer,
    CapConsumerUncharged,
    RepShield,
    RepArmor,
    RepHull,
    PowerTransfer,
    // Neut-related
    Neut,
    NeutNosf,
    NeutAoe,
    NeutBomb,
    NeutDdWarmup,
    NeutFtrAbil,
    // Variants specific to a single effect
    PowerBooster,
}
impl NEffectOutputGetter for NEffectGeneralOutputGetter {
    type Instance = PValue;
    type XArgs = ();

    fn get(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        _xargs: Self::XArgs,
    ) -> Option<Output<Self::Instance>> {
        match self {
            Self::CapConsumer => get_attr_l2(ctx, calc, item_uid, effect, effect.discharge_attr_rid, true),
            Self::CapConsumerUncharged => get_cap_consumer_uncharged(ctx, calc, item_uid, effect),
            Self::RepShield => get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().shield_bonus, true),
            // Use L1 getter because of AARs, they need pre-multiplication value to work with
            Self::RepArmor => get_attr_l1(ctx, calc, item_uid, effect, ctx.ac().armor_dmg_amount, false),
            Self::RepHull => get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().struct_dmg_amount, false),
            Self::PowerTransfer => get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().power_transfer_amount, false),
            // Neut-related
            Self::Neut => get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().energy_neut_amount, true),
            Self::NeutNosf => get_neut_nosf(ctx, calc, item_uid, effect),
            Self::NeutAoe => get_neut_aoe(ctx, calc, item_uid),
            Self::NeutBomb => get_neut_bomb(ctx, calc, item_uid),
            Self::NeutDdWarmup => get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().doomsday_energy_neut_amount, true),
            Self::NeutFtrAbil => get_neut_ftr_abil(ctx, calc, item_uid),
            // Variants specific to a single effect
            Self::PowerBooster => get_power_booster(ctx, calc, item_uid),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter-related private functions
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_attr_l1(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    attr_rid: Option<RAttrId>,
    applied_at_start: bool,
) -> Option<Output<PValue>> {
    Some(Output::Simple(OutputSimple {
        instance: PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l1(ctx, item_uid, attr_rid, Value::ZERO)),
        delay: match applied_at_start {
            true => PValue::ZERO,
            false => funcs::get_effect_duration_s(ctx, calc, item_uid, effect)?,
        },
    }))
}

fn get_attr_l2(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    attr_rid: Option<RAttrId>,
    applied_at_start: bool,
) -> Option<Output<PValue>> {
    Some(Output::Simple(OutputSimple {
        instance: PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(ctx, item_uid, attr_rid, Value::ZERO)),
        delay: match applied_at_start {
            true => PValue::ZERO,
            false => funcs::get_effect_duration_s(ctx, calc, item_uid, effect)?,
        },
    }))
}

#[cold]
#[inline(never)]
fn get_cap_consumer_uncharged(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
) -> Option<Output<PValue>> {
    let Some(charge_uid) = ctx.u_data.items.get(item_uid).get_charge_uid() else {
        // Use regular getter when there is no charge
        return get_attr_l2(ctx, calc, item_uid, effect, effect.discharge_attr_rid, true);
    };
    let not_from_charge = |src: &ModSource| !matches!(src, ModSource::Item(espec) if espec.item_uid == charge_uid);
    Some(Output::Simple(OutputSimple {
        instance: PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2_filtered(
            ctx,
            item_uid,
            effect.discharge_attr_rid,
            not_from_charge,
            Value::ZERO,
        )),
        delay: PValue::ZERO,
    }))
}

fn get_neut_nosf(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, effect: &REffect) -> Option<Output<PValue>> {
    // Not a blood raider ship - not considered as a neut
    if !calc
        .get_item_oattr_ol2(ctx, item_uid, ctx.ac().nos_override)?
        .is_flag_set()
    {
        return None;
    }
    get_attr_l2(ctx, calc, item_uid, effect, ctx.ac().power_transfer_amount, false)
}

fn get_neut_aoe(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<PValue>> {
    let instance = PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(
        ctx,
        item_uid,
        ctx.ac().energy_neut_amount,
        Value::ZERO,
    ));
    let delay = PValue::from_finite_value_clamped(
        calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().doomsday_warning_duration, Value::ZERO) / Value::THOUSAND,
    );
    Some(Output::Simple(OutputSimple { instance, delay }))
}

fn get_neut_bomb(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<PValue>> {
    let instance = calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().energy_neut_amount, Value::ZERO);
    let mut instance = match instance > Value::ZERO {
        true => PValue::from_value_unchecked(instance),
        // Do not return neut output for non-neut bombs
        false => return None,
    };
    if let Some(mult) = ctx.u_data.get_charge_mult(item_uid) {
        instance *= mult;
    }
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}

fn get_neut_ftr_abil(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<PValue>> {
    let mut instance = PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(
        ctx,
        item_uid,
        ctx.ac().ftr_abil_energy_neut_amount,
        Value::ZERO,
    ));
    if let Ok(u_fighter) = ctx.u_data.items.get(item_uid).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        instance *= count.into_pvalue();
    }
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}

fn get_power_booster(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<PValue>> {
    let item = ctx.u_data.items.get(item_uid);
    let charge_uid = item.get_charge_uid()?;
    let attr_consts = ctx.ac();
    let instance = PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(
        ctx,
        charge_uid,
        attr_consts.capacitor_bonus,
        Value::ZERO,
    ));
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}
