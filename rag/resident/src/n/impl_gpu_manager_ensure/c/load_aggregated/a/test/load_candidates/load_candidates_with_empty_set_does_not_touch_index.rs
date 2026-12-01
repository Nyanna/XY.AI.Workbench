use crate::a::access_method::AccessMethod;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::c::loaded_entry::LoadedEntry;
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::load_candidates;

#[test]
fn load_candidates_with_empty_set_does_not_touch_index() {
    let index = FakeIndexScope::new(&[]).with_entries(&[1, 2]);
    let mut calls = 0;
    load_candidates(&index, &EntrySet::empty(), |_, _| calls += 1);
    assert_eq!(calls, 0);
    assert_eq!(index.touches(), 0);
}
