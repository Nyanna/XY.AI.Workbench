use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_root::FakeRoot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

pub(crate) struct FixtureTable {
    pub(crate) swap: TableSwap,
    pub(crate) sink: Arc<FakeSink>,
    pub(crate) root: Arc<FakeRoot>,
    pub(crate) alloc: Arc<Allocator>,
    pub(crate) journal: Arc<Journal>,
}
