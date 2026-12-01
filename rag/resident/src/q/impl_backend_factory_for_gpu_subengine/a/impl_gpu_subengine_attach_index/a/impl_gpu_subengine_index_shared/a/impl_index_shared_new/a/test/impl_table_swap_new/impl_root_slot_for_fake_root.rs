#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_root::FakeRoot;
use crate::a::host_root_slot::HostRootSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::a::root_slot::RootSlot;

impl RootSlot for FakeRoot {
    fn load_acquire(&self) -> u64 {
        self.inner.load_acquire()
    }

    fn store_release(&self, value: u64) {
        self.journal.push(format!("store:{value}"));
        self.inner.store_release(value);
    }
}
