use crate::f::allocator::Allocator;
use crate::i::eviction::Eviction;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_arena::SegmentArena;
use crate::a::structure_lock::StructureLock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::switch_sink::SwitchSink;
use crate::g::table_swap::TableSwap;
use crate::d::update_queue::UpdateQueue;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

pub(crate) struct FakeServices {
    pub(crate) arena: SegmentArena<Arc<Allocator>>,
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) store: Arc<MappingStore>,
    pub(crate) manifests: Arc<ManifestStore>,
    pub(crate) eviction: Arc<Eviction>,
    pub(crate) updates: Arc<UpdateQueue>,
    pub(crate) residency: Arc<Mutex<ResidencyDirectory>>,
    pub(crate) structure: Arc<StructureLock>,
    pub(crate) sink: Arc<SwitchSink>,
    pub(crate) memory: Mutex<Vec<u8>>,
    pub(crate) tables: Mutex<Vec<Vec<u8>>>,
    pub(crate) fail_base: AtomicBool,
    pub(crate) fail_visible: AtomicBool,
    pub(crate) fail_kernel_table: AtomicBool,
}
