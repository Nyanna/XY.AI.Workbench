use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::e::gpu_manager_error::GpuManagerError::DTypeMismatch;
use crate::e::gpu_manager_error::GpuManagerError::Index;
use crate::e::gpu_manager_error::GpuManagerError::IndexWrite;
use crate::e::gpu_manager_error::GpuManagerError::InvalidConfig;
use crate::e::gpu_manager_error::GpuManagerError::InvalidVector;
use crate::e::gpu_manager_error::GpuManagerError::Manifest;
use crate::e::gpu_manager_error::GpuManagerError::Mapping;
use crate::e::gpu_manager_error::GpuManagerError::Memory;
use crate::e::gpu_manager_error::GpuManagerError::Publish;
use crate::e::gpu_manager_error::GpuManagerError::Resolve;
use crate::e::gpu_manager_error::GpuManagerError::SegmentLimit;
use crate::e::gpu_manager_error::GpuManagerError::Slot;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use crate::e::gpu_manager_error::GpuManagerError::TooManyTokens;
use crate::e::gpu_manager_error::GpuManagerError::UnknownSegment;
use crate::e::gpu_manager_error::GpuManagerError::VramSync;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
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

impl Display for GpuManagerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidConfig(m) => {
                write!(f, "ungültige GPU-Manager-Konfiguration: {m}")
            }
            Index(m) => write!(f, "Index nicht verfügbar: {m}"),
            Resolve(e) => write!(f, "scope resolution failed: {e}"),
            DTypeMismatch { index, configured } => {
                write!(f, "dtype mismatch: index {index:?}, configured {configured:?}")
            }
            InvalidVector { len, row_bytes } => {
                write!(f, "vector of {len} bytes is not a multiple of the row size {row_bytes}")
            }
            TooManyTokens { tokens, max } => {
                write!(f, "{tokens} tokens exceed the slot limit of {max}")
            }
            Arena(e) => write!(f, "segment arena: {e}"),
            SegmentLimit => f.write_str("global slot space exhausted"),
            UnknownSegment(id) => write!(f, "unknown segment {id}"),
            Slot(e) => write!(f, "slot layout: {e}"),
            SlotWrite(e) => write!(f, "slot write: {e}"),
            Publish(e) => write!(f, "table publish: {e}"),
            Mapping(e) => write!(f, "mapping publish: {e}"),
            Manifest(e) => write!(f, "manifest publish: {e}"),
            Memory(m) => write!(f, "device memory: {m}"),
            VramSync(m) => write!(f, "VRAM sync: {m}"),
            IndexWrite(e) => write!(f, "index write: {e}"),
        }
    }
}
