use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::a::payload_ref::PayloadRef;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::v_::V;
use crate::c::verdict::Verdict;
use crate::e::check::check;
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::clone::Clone;
use std::ops::Deref;
use std::sync::Arc;

#[test]
fn writer_write_many_in_input_order() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>);
    let items = [(EntryId(5), prConsistency(&V, b"")), (EntryId(2), prConsistency(&V, b""))];
    let ids = w.write_many(&items).unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0].id, EntryId(5));
    assert_eq!(ids[1].id, EntryId(2));
    for i in &ids {
        assert_eq!(check(&* ix, i), Verdict::Current);
    }
}
