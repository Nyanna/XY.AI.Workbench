use crate::a::d_type_d::DTypeD;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::b::index_error::IndexError;
use crate::b::manifest_error::ManifestError;
use crate::b::map_error::MapError;
use crate::c::resolve_error::ResolveError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::slot_error::SlotError;
use crate::c::table_swap_error::TableSwapError;
use crate::d::write_error::WriteError;
use std::fmt;

impl fmt::Display for GpuManagerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuManagerError::InvalidConfig(m) => {
                write!(f, "ungültige GPU-Manager-Konfiguration: {m}")
            }
            GpuManagerError::Index(m) => write!(f, "Index nicht verfügbar: {m}"),
            GpuManagerError::Resolve(e) => write!(f, "scope resolution failed: {e}"),
            GpuManagerError::DTypeMismatch { index, configured } => {
                write!(f, "dtype mismatch: index {index:?}, configured {configured:?}")
            }
            GpuManagerError::InvalidVector { len, row_bytes } => {
                write!(f, "vector of {len} bytes is not a multiple of the row size {row_bytes}")
            }
            GpuManagerError::TooManyTokens { tokens, max } => {
                write!(f, "{tokens} tokens exceed the slot limit of {max}")
            }
            GpuManagerError::Arena(e) => write!(f, "segment arena: {e}"),
            GpuManagerError::SegmentLimit => f.write_str("global slot space exhausted"),
            GpuManagerError::UnknownSegment(id) => write!(f, "unknown segment {id}"),
            GpuManagerError::Slot(e) => write!(f, "slot layout: {e}"),
            GpuManagerError::SlotWrite(e) => write!(f, "slot write: {e}"),
            GpuManagerError::Publish(e) => write!(f, "table publish: {e}"),
            GpuManagerError::Mapping(e) => write!(f, "mapping publish: {e}"),
            GpuManagerError::Manifest(e) => write!(f, "manifest publish: {e}"),
            GpuManagerError::Memory(m) => write!(f, "device memory: {m}"),
            GpuManagerError::VramSync(m) => write!(f, "VRAM sync: {m}"),
            GpuManagerError::IndexWrite(e) => write!(f, "index write: {e}"),
        }
    }
}
