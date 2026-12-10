use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::c::loaded_entry::LoadedEntry;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::indexes::indexes;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::loaded_ids::loaded_ids;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::ops::Index;

#[test]
fn aggregated_marks_missing_entries_as_none() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [2]))]);
    let out = runLoad(vec![requestLoad(1, setLoad(& [5, 2]))], &idx);
    let loaded = out[0].result.as_ref().unwrap();
    assert_eq!(loaded_ids(loaded), vec![2, 5]);
    assert!(loaded[0].1.is_some());
    assert!(loaded[1].1.is_none());
}
