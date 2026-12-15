use crate::a::entry_id::EntryId;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::c::loaded_entry::LoadedEntry;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::indexes::indexes;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::loaded_ids::loaded_ids;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::ops::Index;

#[test]
fn aggregated_unavailable_index_does_not_affect_others() {
    let idx = indexes(vec![(2, FakeIndexLoad::new(& [1]))]);
    let out = runLoad(vec![requestLoad(1, setLoad(& [1])), requestLoad(2, setLoad(& [1]))], &idx);
    assert_eq!(out[0].index, 1);
    assert_eq!(out[0].result.as_ref().unwrap_err(), & ResolveError::IndexUnavailable);
    assert_eq!(loaded_ids(out[1].result.as_ref().unwrap()), vec![1]);
}
