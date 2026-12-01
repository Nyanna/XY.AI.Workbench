#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::a::lock::lock;
use std::string::String;

impl Journal {
    pub(crate) fn push(&self, entry: String) {
        lock(&self.0).push(entry);
    }
}
