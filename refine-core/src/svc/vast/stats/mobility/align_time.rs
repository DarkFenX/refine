use crate::{
    PValue, Value,
    svc::{Calc, SvcCtx, Vast, err::IntStatItemError, vast::stats::item_checks::check_drone_fighter_ship_no_struct},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct StatAlignTime {
    /// Time in seconds it takes to reach 75% speed from standstill.
    pub exact: PValue,
    /// Exact time rounded up to a server tick, this is how much it takes to align in game.
    pub rounded: PValue,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum StatAlignTimeError {
    #[error("agility should be > 0, but is {0}")]
    Agility(Value),
    #[error("mass should be > 0, but is {0}")]
    Mass(Value),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Result of calculation of -math.log(0.25) / 1000000 using 64-bit python 2.7
const ALIGN_TIME_CONST: PValue = PValue::from_finite_f64_clamped(f64::from_bits(0x3eb7_4216_c502_a54f));

impl Vast {
    pub(in crate::svc) fn get_stat_item_align_time(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
    ) -> Result<StatAlignTime, IntStatItemError<StatAlignTimeError>> {
        check_drone_fighter_ship_no_struct(ctx.u_data, item_uid)?;
        Self::internal_get_stat_item_align_time_unchecked(ctx, calc, item_uid).map_err(IntStatItemError::StatSpecific)
    }
    fn internal_get_stat_item_align_time_unchecked(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
    ) -> Result<StatAlignTime, StatAlignTimeError> {
        let attr_consts = ctx.ac();
        let agility = calc.get_item_oattr_ffb_l2(ctx, item_uid, attr_consts.agility, Value::ZERO);
        let agility = match agility > Value::ZERO {
            true => PValue::from_value_unchecked(agility),
            false => return Err(StatAlignTimeError::Agility(agility)),
        };
        let mass = calc.get_item_oattr_ffb_l2(ctx, item_uid, attr_consts.mass, Value::ZERO);
        let mass = match mass > Value::ZERO {
            true => PValue::from_value_unchecked(mass),
            false => return Err(StatAlignTimeError::Mass(mass)),
        };
        let exact = ALIGN_TIME_CONST * agility * mass;
        Ok(StatAlignTime {
            exact,
            rounded: exact.ceil_tick(),
        })
    }
}
