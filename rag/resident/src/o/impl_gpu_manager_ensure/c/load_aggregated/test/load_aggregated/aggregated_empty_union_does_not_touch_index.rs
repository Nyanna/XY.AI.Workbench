use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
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
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
use std::ops::Index;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn aggregated_empty_union_does_not_touch_index() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [1, 2]))]);
    let out = runLoad(
        vec![
            requestLoad(1, Scope::Set(EntrySet::empty())), requestLoad(1,
                                                                       Scope::Set(EntrySet::empty())),
        ],
        &idx,
    );
    assert_eq!(out[0].result, Ok(Vec::new()));
    assert_eq!(idx[& 1].touches(), 0);
}
