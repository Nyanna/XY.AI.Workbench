use crate::a::wake_wake::WakeWake;
use std::clone::Clone;

/// Per-sub-engine handle. Cheap to clone.
#[derive(Clone)]
pub(crate) struct SubengineNotifier {
    pub(crate) wake: WakeWake,
}
