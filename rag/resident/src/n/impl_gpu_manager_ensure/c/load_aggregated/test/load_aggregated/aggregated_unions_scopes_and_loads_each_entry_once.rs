use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::n::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::c::loaded_entry::LoadedEntry;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::indexes::indexes;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::loaded_ids::loaded_ids;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn aggregated_unions_scopes_and_loads_each_entry_once() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [1, 2, 3, 4, 9]))]);
    let out = runLoad(vec![requestLoad(1, setLoad(& [3, 1, 2])), requestLoad(1, setLoad(& [3, 4]))], &idx);
    assert_eq!(out.len(), 1);
    let loaded = out[0].result.as_ref().unwrap();
    assert_eq!(loaded_ids(loaded), vec![1, 2, 3, 4]);
    assert!(loaded.iter().all(| (_, e) | e.is_some()));
    let mut reads = idx[&1].reads();
    reads.sort_unstable();
    assert_eq!(reads, vec![1, 2, 3, 4]);
}
