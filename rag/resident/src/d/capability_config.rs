use crate::c::capability_set::CapabilitySet;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::vec::Vec;

/// Detection input; `None` selects the default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CapabilityConfig {
    pub(crate) batch_sizes: Option<Vec<u32>>,
    pub(crate) tile_sizes: Option<Vec<u32>>,
    pub(crate) max_seq_len: Option<u32>,
    /// Given kernel set; `None` selects the built-in catalog.
    pub(crate) kernels: Option<CapabilitySet>,
}
