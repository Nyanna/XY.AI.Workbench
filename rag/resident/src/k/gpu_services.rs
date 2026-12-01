use crate::a::addr::Addr;
use crate::f::allocator::Allocator;
use crate::d::event::Event;
use crate::i::eviction::Eviction;
use crate::e::lane::Lane;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_arena::SegmentArena;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use crate::d::update_queue::UpdateQueue;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;

/// Implemented by the GPU sub-engine, once per attached index.
pub(crate) trait GpuServices: Send + Sync {
    /// Arena `IndexSegments`.
    fn arena(&self) -> &SegmentArena<Arc<Allocator>>;
    fn table_swap(&self) -> &Arc<TableSwap>;
    fn mapping_store(&self) -> &Arc<MappingStore>;
    fn manifests(&self) -> &Arc<ManifestStore>;
    /// `Tier::Vram` is used.
    fn eviction(&self) -> &Arc<Eviction>;
    fn updates(&self) -> &Arc<UpdateQueue>;
    /// Shared with the Communication-Slot, which holds the mutex for a whole pass.
    fn residency(&self) -> &Arc<Mutex<ResidencyDirectory>>;
    fn structure_lock(&self) -> &Arc<StructureLock>;
    /// Device address of byte 0 of the region (the segment base).
    fn device_base(&self, handle: &RegionHandle) -> Option<Addr>;
    /// Writes `bytes` at `offset` (relative to byte 0 of `handle`). The returned event
    /// completes when the content is visible to the device.
    fn write_visible(
        &self,
        handle: &RegionHandle,
        offset: u64,
        bytes: &[u8],
    ) -> Result<Event, String>;
    /// Writes `table` (`SegmentEntry[]` bytes) to VRAM, ordered before work later submitted
    /// on `lane`. Returns the device address of the written table.
    fn write_kernel_table(&self, lane: &mut Lane, table: &[u8]) -> Result<u64, String>;
}
