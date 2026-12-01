/// Marks the lifetime of one cycle. Dropping it ends the cycle scope, also while unwinding.
pub(crate) trait CycleGuard {}
