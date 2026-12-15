use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl FakeIndexLoad {
    pub(crate) fn touches(&self) -> usize {
        self.touches.load(SeqCst)
    }
}
