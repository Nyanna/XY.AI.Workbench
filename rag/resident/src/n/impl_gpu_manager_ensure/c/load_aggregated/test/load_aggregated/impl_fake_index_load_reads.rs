#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::clone::Clone;
use std::vec::Vec;

impl FakeIndexLoad {
    pub(crate) fn reads(&self) -> Vec<u64> {
        self.reads.lock().unwrap().clone()
    }
}
