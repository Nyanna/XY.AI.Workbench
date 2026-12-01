#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use std::sync::atomic::Ordering;

impl FakeIndexScope {
    pub(crate) fn touches(&self) -> usize {
        self.touches.load(Ordering::SeqCst)
    }
}
