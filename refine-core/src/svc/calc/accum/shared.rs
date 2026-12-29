use crate::{PValue, UnitInterval, Value, ad::AItemCatId};

const PENALTY_IMMUNE_ITEM_CATS: [AItemCatId; 5] = [
    AItemCatId::SHIP,
    AItemCatId::CHARGE,
    AItemCatId::SKILL,
    AItemCatId::IMPLANT,
    AItemCatId::SUBSYSTEM,
];
/// Result of calculation of math.exp((i / 2.67) ** 2.0) using 64-bit python 2.7, with i being
/// position of penalizable value in chain. In EVE client, it seems to have max of 8 values, after
/// which modifications are ignored.
pub(super) const PENALTY_MULTS: [UnitInterval; 8] = [
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x3ff0_0000_0000_0000)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x3ff2_68d0_24fc_2657)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x3ffc_0a9e_ea34_dd40)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x400c_45e5_6578_8da0)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x4022_de86_0d1e_1273)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x4040_abec_60cb_53f1)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x4063_800e_9ca1_aa8e)),
    UnitInterval::from_f64_clamped(1.0 / f64::from_bits(0x408e_320f_ff24_307e)),
];

pub(super) fn is_penal(attr_penalizable: bool, affector_item_cat_aid: &AItemCatId) -> bool {
    attr_penalizable && !PENALTY_IMMUNE_ITEM_CATS.contains(affector_item_cat_aid)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Additive math
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) trait AddMath {
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value;
    fn apply_raw(base: Value, raw: Value) -> Value;
}

pub(super) struct AddMathAdd;
impl AddMath for AddMathAdd {
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
        diminish_normal(raw, proj_mult, res_mult)
    }
    fn apply_raw(base: Value, raw: Value) -> Value {
        base + raw
    }
}

pub(super) struct AddMathSub;
impl AddMath for AddMathSub {
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
        diminish_normal(raw, proj_mult, res_mult)
    }
    fn apply_raw(base: Value, raw: Value) -> Value {
        base - raw
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Multiplicative math - formulas and order of operations are the same as in EVE client, to have the
// same float errors
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) trait MultMath {
    fn check_raw(raw: Value) -> bool;
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value;
    fn apply_raw(base: Value, raw: Value) -> Value;
    fn raw_to_mult(raw: Value) -> Value;
    fn raw_to_mult_change(raw: Value) -> Value {
        Self::raw_to_mult(raw) - Value::ONE
    }
    fn mult_to_raw(mult: Value) -> Value;
}

pub(super) struct MultMathMul;
impl MultMath for MultMathMul {
    fn check_raw(_raw: Value) -> bool {
        true
    }
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
        match proj_mult.reduce(res_mult.map(|v| v.into_pvalue()), |x, y| x * y) {
            Some(PValue::ONE) | None => raw,
            Some(mult) => Self::raw_to_mult_change(raw).mul_add(mult.into_value(), Value::ONE),
        }
    }
    fn apply_raw(base: Value, raw: Value) -> Value {
        base * raw
    }
    fn raw_to_mult(raw: Value) -> Value {
        raw
    }
    fn mult_to_raw(mult: Value) -> Value {
        mult
    }
}

pub(super) struct MultMathDiv;
impl MultMath for MultMathDiv {
    fn check_raw(raw: Value) -> bool {
        raw != Value::ZERO
    }
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
        match proj_mult.reduce(res_mult.map(|v| v.into_pvalue()), |x, y| x * y) {
            Some(PValue::ONE) | None => raw,
            Some(mult) => Value::ONE / Self::raw_to_mult_change(raw).mul_add(mult.into_value(), Value::ONE),
        }
    }
    fn apply_raw(base: Value, raw: Value) -> Value {
        base / raw
    }
    fn raw_to_mult(raw: Value) -> Value {
        Value::ONE / raw
    }
    fn mult_to_raw(mult: Value) -> Value {
        Value::ONE / mult
    }
}

pub(super) struct MultMathPerc;
impl MultMath for MultMathPerc {
    fn check_raw(_raw: Value) -> bool {
        true
    }
    fn diminish_raw(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
        diminish_normal(raw, proj_mult, res_mult)
    }
    fn apply_raw(base: Value, raw: Value) -> Value {
        base * (Value::HUNDRED + raw) / Value::HUNDRED
    }
    fn raw_to_mult(raw: Value) -> Value {
        raw.perc_change_to_mult()
    }
    fn mult_to_raw(mult: Value) -> Value {
        mult.mul_add(Value::HUNDRED, -Value::HUNDRED)
    }
}

pub(super) fn penalize_mult_change(mult_change: Value, pen_mult: UnitInterval) -> Value {
    mult_change * pen_mult.into_value() + Value::ONE
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Misc
////////////////////////////////////////////////////////////////////////////////////////////////////
fn diminish_normal(raw: Value, proj_mult: Option<PValue>, res_mult: Option<UnitInterval>) -> Value {
    match proj_mult.reduce(res_mult.map(|v| v.into_pvalue()), |x, y| x * y) {
        Some(mult) => raw * mult,
        None => raw,
    }
}
