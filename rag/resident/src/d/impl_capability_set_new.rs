use crate::c::capability_set::CapabilitySet;
use std::default::Default;

impl CapabilitySet {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
