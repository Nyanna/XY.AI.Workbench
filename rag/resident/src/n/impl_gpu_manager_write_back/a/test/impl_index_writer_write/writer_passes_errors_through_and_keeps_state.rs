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
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn writer_passes_errors_through_and_keeps_state() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>);
    let err = w.write(EntryId(1), prConsistency(&[0; 3], b"")).unwrap_err();
    assert_eq!(err, IndexError::InvalidVectorLength { len : 3, elem_size : 4 });
    assert!(ix.stamps().is_empty());
}
