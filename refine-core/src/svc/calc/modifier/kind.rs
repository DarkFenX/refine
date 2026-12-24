#[derive(Copy, Clone, PartialEq)]
pub(in crate::svc::calc) enum ModifierKind {
    Local,
    Buff,
    FleetBuff,
    System,
    Targeted,
}
