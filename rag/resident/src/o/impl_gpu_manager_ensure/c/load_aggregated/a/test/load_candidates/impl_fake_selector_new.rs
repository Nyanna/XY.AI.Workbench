#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::b::index_error::IndexError;
use std::option::Option::None;
use std::sync::Mutex;
use std::vec::Vec;

impl FakeSelector {
    pub(crate) fn new(cells: &[u64]) -> Self {
        Self {
            cells: cells.to_vec(),
            error: None,
            calls: Mutex::new(Vec::new()),
        }
    }
}
