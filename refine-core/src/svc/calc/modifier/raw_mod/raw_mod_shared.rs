use crate::{
    rd::{RAttrId, REffectProjModSpec},
    svc::calc::{AffecteeFilter, AggrMode, CalcOp, ModifierKind},
};

#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct RawModifierGen<A> {
    pub(in crate::svc::calc) affector: A,
    pub(in crate::svc::calc) body: RawModBody,
}

/// Contents of a modifier, except for its affector data.
#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct RawModBody {
    pub(in crate::svc::calc) kind: ModifierKind,
    pub(in crate::svc::calc) op: CalcOp,
    pub(in crate::svc::calc) aggr_mode: AggrMode,
    pub(in crate::svc::calc) affectee_filter: AffecteeFilter,
    pub(in crate::svc::calc) affectee_attr_rid: RAttrId,
    // Buff-related
    pub(in crate::svc::calc) buff_type_attr_rid: Option<RAttrId> = None,
    // Projection-related
    pub(in crate::svc::calc) proj_spec: Option<REffectProjModSpec> = None,
    pub(in crate::svc::calc) resist_attr_rid: Option<RAttrId> = None,
}
