#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use std::clone::Clone;
use std::option::Option;
use std::vec::Vec;

impl FakeSelector {
    pub(crate) fn calls(&self) -> Vec<(u32, Option<f32>)> {
        self.calls.lock().unwrap().clone()
    }
}
