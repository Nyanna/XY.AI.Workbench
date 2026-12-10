#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
use std::collections::HashMap;
use std::vec::Vec;

#[test]
fn aggregated_empty_input_yields_empty() {
    let out = runLoad(Vec::new(), &HashMap::new());
    assert!(out.is_empty());
}
