use crate::c::capability_set::CapabilitySet;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetectedCapabilities {
    pub(crate) capabilities: CapabilitySet,
    pub(crate) max_seq_len: u32,
}

#[cfg(test)]
#[path = "test/detected_capabilities.rs"]
mod tests;
