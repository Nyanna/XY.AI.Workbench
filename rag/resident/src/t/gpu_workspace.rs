use crate::a::device_block::DeviceBlock;
use crate::c::access_region::AccessRegion;
use crate::g::allocator_set::AllocatorSet;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::OnceLock;

/// Workspace arena of a GPU sub-engine. Step outputs that stay on the device live in regions of
/// it, one region per task; the step that materializes or consumes the output releases it.
pub(crate) struct GpuWorkspace {
    pub(crate) ordinal: u32,
    pub(crate) allocators: Arc<AllocatorSet>,
    pub(crate) region: AccessRegion,
    /// Device address of byte 0 of the arena.
    pub(crate) base: u64,
    /// Candle view of the arena, opened on first use.
    pub(crate) block: OnceLock<Result<DeviceBlock, String>>,
}
