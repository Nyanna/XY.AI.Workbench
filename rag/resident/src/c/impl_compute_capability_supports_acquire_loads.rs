use crate::a::compute_capability::ComputeCapability;
use crate::b::min_acquire_cc::MIN_ACQUIRE_CC;
use std::cmp::PartialOrd;

impl ComputeCapability {
    pub(crate) fn supports_acquire_loads(&self) -> bool {
        *self >= MIN_ACQUIRE_CC
    }
}

#[cfg(test)]
#[path = "test/impl_compute_capability_supports_acquire_loads.rs"]
mod tests;
