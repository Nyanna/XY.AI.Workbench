use crate::a::entry_id::EntryId;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct MirrorReport {
    pub(crate) written: Vec<(EntryId, Stamp)>,
    pub(crate) failed: Vec<(EntryId, GpuManagerError)>,
}
