use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_root::FakeRoot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::host_root_slot::HostRootSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::b::region_handle::RegionHandle;
use crate::a::root_slot::RootSlot;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_allocator_table::make_allocatorTable;
use std::clone::Clone;
use std::collections::HashMap;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

pub(crate) fn fixtureTable(capacity: u64) -> FixtureTable {
    let journal = Arc::new(Journal::default());
    let sink = Arc::new(FakeSink {
        journal: Arc::clone(&journal),
        fail: AtomicBool::new(false),
        panic_next: AtomicBool::new(false),
        written: Mutex::new(HashMap::new()),
        regions: Mutex::new(Vec::new()),
    });
    let root = Arc::new(FakeRoot {
        inner: HostRootSlot::new(),
        journal: Arc::clone(&journal),
    });
    let alloc = make_allocatorTable(capacity);
    let swap = TableSwap::new(
        Arc::clone(&alloc),
        Arc::clone(&sink) as Arc<dyn TableSink>,
        Arc::clone(&root) as Arc<dyn RootSlot>,
    );
    FixtureTable {
        swap,
        sink,
        root,
        alloc,
        journal,
    }
}
