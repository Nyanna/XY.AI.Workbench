use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::v_::V;
use crate::c::verdict::Verdict;
use crate::e::check::check;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;

#[test]
fn deleted_and_recreated_is_stale() {
    let ix = MemIndexConsistency::new();
    let s = ix.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    let held = EntryIdentity::new(EntryId(1), s);
    ix.delete(EntryId(1)).unwrap();
    assert_eq!(check(& ix, & held), Verdict::Gone);
    ix.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    assert!(matches!(check(& ix, & held), Verdict::Stale { .. }));
}
