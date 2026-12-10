use crate::a::addr::Addr;
use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::device_origin::DEVICE_ORIGIN;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::k::gpu_services::GpuServices;
use crate::e::lane::Lane;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_arena::SegmentArena;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use crate::d::update_queue::UpdateQueue;
use crate::a::lock::lock;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

impl GpuServices for FakeServices {
    fn arena(&self) -> &SegmentArena<Arc<Allocator>> {
        &self.arena
    }

    fn device_base(&self, handle: &RegionHandle) -> Option<Addr> {
        if self.fail_base.load(Ordering::SeqCst) {
            return None;
        }
        Some(Addr(DEVICE_ORIGIN + handle.offset()))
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
        &self.swap
    }

    fn updates(&self) -> &Arc<UpdateQueue> {
        &self.updates
    }

    fn write_kernel_table(&self, _lane: &mut Lane, table: &[u8]) -> Result<u64, String> {
        if self.fail_kernel_table.load(Ordering::SeqCst) {
            return Err("kernel table write failed".to_string());
        }
        let mut tables = lock(&self.tables);
        tables.push(table.to_vec());
        Ok(0x2000_0000 + tables.len() as u64 * 0x1000)
    }

    fn write_visible(
        &self,
        handle: &RegionHandle,
        offset: u64,
        bytes: &[u8],
    ) -> Result<Event, String> {
        if self.fail_visible.load(Ordering::SeqCst) {
            return Err("device write failed".to_string());
        }
        let start = (handle.offset() + offset) as usize;
        let mut memory = lock(&self.memory);
        let end = start + bytes.len();
        if end > memory.len() {
            return Err("write beyond the device memory".to_string());
        }
        memory[start..end].copy_from_slice(bytes);
        let (event, signal) = Event::cpu();
        signal.signal();
        Ok(event)
    }
}
