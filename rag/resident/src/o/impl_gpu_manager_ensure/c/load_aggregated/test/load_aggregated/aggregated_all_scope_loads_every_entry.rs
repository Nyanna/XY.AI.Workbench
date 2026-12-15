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
use std::ops::Index;

#[test]
fn aggregated_all_scope_loads_every_entry() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [7, 3, 5]))]);
    let out = runLoad(vec![requestLoad(1, Scope::All)], &idx);
    assert_eq!(loaded_ids(out[0].result.as_ref().unwrap()), vec![3, 5, 7]);
}
