#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::ops::Deref;

impl FakeIndexLoad {
    pub(crate) fn rendezvous_met(&self) -> bool {
        *self.met.lock().unwrap()
    }
}
