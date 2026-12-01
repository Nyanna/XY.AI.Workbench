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
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn aggregated_resolve_failure_loads_nothing_for_that_index() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [1, 2])), (2, FakeIndexLoad::new(& [1]))]);
    let out = runLoad(
        vec![
            requestLoad(1, setLoad(& [1])), requestLoad(1, Scope::Subtree { root : 1 }), requestLoad(2,
                                                                                                     setLoad(& [1])),
        ],
        &idx,
    );
    assert!(matches!(out[0].result, Err(ResolveError::Unsupported { .. })));
    assert_eq!(idx[& 1].touches(), 0);
    assert_eq!(loaded_ids(out[1].result.as_ref().unwrap()), vec![1]);
}
