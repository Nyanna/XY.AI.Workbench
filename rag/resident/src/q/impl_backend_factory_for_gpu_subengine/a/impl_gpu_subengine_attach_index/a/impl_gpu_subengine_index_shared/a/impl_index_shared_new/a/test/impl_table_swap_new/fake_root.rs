use crate::a::host_root_slot::HostRootSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use std::sync::Arc;

pub(crate) struct FakeRoot {
    pub(crate) inner: HostRootSlot,
    pub(crate) journal: Arc<Journal>,
}
