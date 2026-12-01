#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
use crate::a::lock::lock;
use std::option::Option;
use std::vec::Vec;

impl FakeSink {
    pub(crate) fn bytes_at(&self, offset: u64) -> Option<Vec<u8>> {
        lock(&self.written).get(&offset).cloned()
    }
}
