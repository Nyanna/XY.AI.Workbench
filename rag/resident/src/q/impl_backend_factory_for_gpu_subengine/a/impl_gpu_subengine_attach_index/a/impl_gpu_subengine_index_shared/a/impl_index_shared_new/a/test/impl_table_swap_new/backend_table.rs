#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn backendTable(size: usize) -> Arc<VecBackend> {
    Arc::new(VecBackend {
        data: Mutex::new(vec![0; size]),
    })
}
