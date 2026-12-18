#[derive(Copy, Clone)]
pub(in crate::svc) enum CycleFailureReason {
    NoDuration,
    NotEnoughCharges,
}
