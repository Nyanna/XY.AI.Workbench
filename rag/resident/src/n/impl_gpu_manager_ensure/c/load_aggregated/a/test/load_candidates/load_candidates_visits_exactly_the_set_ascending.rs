use crate::a::access_method::AccessMethod;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::c::loaded_entry::LoadedEntry;
use crate::a::stamp::Stamp;
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::load_candidates;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn load_candidates_visits_exactly_the_set_ascending() {
    let index = FakeIndexScope::new(&[]).with_entries(&[1, 2, 3, 4, 5, 6]);
    let candidates = EntrySet::from_ids([5, 2, 4, 99]);
    let mut seen = Vec::new();
    load_candidates(
        &index,
        &candidates,
        |id, loaded| {
            seen.push((id.0, loaded.map(|l| l.stamp)));
        },
    );
    assert_eq!(
        seen, vec![(2, Some(Stamp(102))), (4, Some(Stamp(104))), (5, Some(Stamp(105))),
        (99, None),]
    );
    assert_eq!(* index.reads.lock().unwrap(), vec![2, 4, 5]);
}
