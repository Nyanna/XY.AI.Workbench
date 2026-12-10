use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::a::host_root_slot::HostRootSlot;
use crate::a::mib_arenas::MIBArenas;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::root_slot::RootSlot;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::store_config::StoreConfig;
use crate::a::structure_lock::StructureLock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::switch_sink::SwitchSink;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::allocator_set_fn::allocator_set;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

impl FakeServices {
    pub(crate) fn new(capacity: u64) -> Arc<FakeServices> {
        let allocators = allocator_set(capacity);
        let table_allocators = allocator_set(8 * MIBArenas);
        let sink = Arc::new(SwitchSink {
            fail: AtomicBool::new(false),
        });
        let swap = Arc::new(
            TableSwap::new(
                table_allocators.shared(ArenaKind::IndexSegments).unwrap(),
                Arc::clone(&sink) as Arc<dyn TableSink>,
                Arc::new(HostRootSlot::new()) as Arc<dyn RootSlot>,
            ),
        );
        let store = Arc::new(MappingStore::new());
        let eviction = Arc::new(
            Eviction::new(
                "index",
                Arc::clone(&swap),
                Arc::clone(&store),
                Arc::clone(&allocators),
                TierBudget::new(capacity, 0, 0),
                TierBudget::new(capacity, 0, 0),
            ),
        );
        let arena = SegmentArena::new(
                allocators.shared(ArenaKind::IndexSegments).unwrap(),
                SegmentArenaConfig::default(),
            )
            .unwrap();
        Arc::new(FakeServices {
            arena,
            swap,
            store,
            manifests: Arc::new(ManifestStore::new(StoreConfig::default())),
            eviction,
            updates: Arc::new(UpdateQueue::new()),
            residency: Arc::new(Mutex::new(ResidencyDirectory::new())),
            structure: Arc::new(StructureLock::new()),
            sink,
            memory: Mutex::new(vec![0u8; capacity as usize]),
            tables: Mutex::new(Vec::new()),
            fail_base: AtomicBool::new(false),
            fail_visible: AtomicBool::new(false),
            fail_kernel_table: AtomicBool::new(false),
        })
    }
}
