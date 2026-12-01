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
use crate::e::check_many::check_many;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::ident::ident;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::iter::Iterator;

#[test]
fn check_many_order_duplicates_and_empty() {
    let ix = MemIndexConsistency::new();
    let a = ix.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    let b = ix.write(EntryId(2), prConsistency(&V, b"")).unwrap();
    assert!(check_many(& ix, & []).is_empty());
    let held = [
        EntryIdentity::new(EntryId(2), b),
        ident(7, 1),
        EntryIdentity::new(EntryId(1), a),
        ident(1, 999),
        EntryIdentity::new(EntryId(1), a),
    ];
    let v = check_many(&ix, &held);
    assert_eq!(v.len(), 5);
    assert_eq!(v[0], Verdict::Current);
    assert_eq!(v[1], Verdict::Gone);
    assert_eq!(v[2], Verdict::Current);
    assert_eq!(v[3], Verdict::Stale { winner : EntryIdentity::new(EntryId(1), a) });
    assert_eq!(v[4], Verdict::Current);
    for (h, verdict) in held.iter().zip(&v) {
        assert_eq!(check(& ix, h), * verdict);
    }
}
