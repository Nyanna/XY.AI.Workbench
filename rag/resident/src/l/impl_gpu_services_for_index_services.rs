use crate::a::addr::Addr;
use crate::f::allocator::Allocator;
use crate::d::event::Event;
use crate::i::eviction::Eviction;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::k::gpu_services::GpuServices;
use crate::k::index_services::IndexServices;
use crate::h::index_shared::IndexShared;
use crate::e::lane::Lane;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_arena::SegmentArena;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use crate::d::update_queue::UpdateQueue;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;

impl GpuServices for IndexServices {
    fn arena(&self) -> &SegmentArena<Arc<Allocator>> {
        &self.shared.arena
    }

    fn device_base(&self, handle: &RegionHandle) -> Option<Addr> {
        self.backend.device_base(self.ordinal, handle)
    }

    fn eviction(&self) -> &Arc<Eviction> {
        &self.eviction
    }

    fn manifests(&self) -> &Arc<ManifestStore> {
        &self.manifests
    }

    fn mapping_store(&self) -> &Arc<MappingStore> {
        &self.store
    }

    fn residency(&self) -> &Arc<Mutex<ResidencyDirectory>> {
        &self.residency
    }

    fn structure_lock(&self) -> &Arc<StructureLock> {
        &self.structure
    }

    fn table_swap(&self) -> &Arc<TableSwap> {
        &self.shared.swap
    }

    fn updates(&self) -> &Arc<UpdateQueue> {
        &self.updates
    }

    fn write_kernel_table(&self, lane: &mut Lane, table: &[u8]) -> Result<u64, String> {
        self.backend.write_kernel_table(self.ordinal, lane, table)
    }

    fn write_visible(
        &self,
        handle: &RegionHandle,
        offset: u64,
        bytes: &[u8],
    ) -> Result<Event, String> {
        self.backend.write_visible(self.ordinal, handle, offset, bytes)
    }
}
