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
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn writer_delete() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>);
    assert_eq!(w.delete(EntryId(1)).unwrap(), None);
    w.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    assert!(w.delete(EntryId(1)).unwrap().is_some());
    assert_eq!(ix.stamp(EntryId(1)), None);
}
