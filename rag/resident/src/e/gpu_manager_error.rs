use crate::a::d_type_d::DTypeD;
use crate::b::index_error::IndexError;
use crate::b::manifest_error::ManifestError;
use crate::b::map_error::MapError;
use crate::c::resolve_error::ResolveError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::slot_error::SlotError;
use crate::c::table_swap_error::TableSwapError;
use crate::d::write_error::WriteError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GpuManagerError {
    InvalidConfig(String),
    Index(String),
    Resolve(ResolveError),
    DTypeMismatch { index: DTypeD, configured: DTypeD },
    InvalidVector { len: usize, row_bytes: usize },
    TooManyTokens { tokens: u32, max: u32 },
    Arena(SegmentArenaError),
    SegmentLimit,
    UnknownSegment(u64),
    Slot(SlotError),
    SlotWrite(WriteError),
    Publish(TableSwapError),
    Mapping(MapError),
    Manifest(ManifestError),
    Memory(String),
    VramSync(String),
    IndexWrite(IndexError),
}

#[cfg(test)]
#[path = "test/gpu_manager_error.rs"]
mod tests;
