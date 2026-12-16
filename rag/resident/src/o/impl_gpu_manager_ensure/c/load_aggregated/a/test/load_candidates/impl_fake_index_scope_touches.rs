use std::sync::atomic::Ordering::SeqCst;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;

impl FakeIndexScope {
    pub(crate) fn touches(&self) -> usize {
        self.touches.load(SeqCst)
    }
}
