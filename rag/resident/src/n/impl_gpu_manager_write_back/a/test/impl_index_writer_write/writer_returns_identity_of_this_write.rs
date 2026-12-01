use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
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
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn writer_returns_identity_of_this_write() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>);
    let a = w.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    let b = w.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    assert_ne!(a.stamp, b.stamp);
    assert_eq!(EntryIdentity::of(&* ix, EntryId(1)), Some(b));
    assert_eq!(check(&* ix, & a), Verdict::Stale { winner : b });
}
