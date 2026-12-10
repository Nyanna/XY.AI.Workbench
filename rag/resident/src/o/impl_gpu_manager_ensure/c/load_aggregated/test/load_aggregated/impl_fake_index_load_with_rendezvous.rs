#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl FakeIndexLoad {
    pub(crate) fn with_rendezvous(mut self, counter: Arc<AtomicUsize>) -> Self {
        self.rendezvous = Some(counter);
        self
    }
}
