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
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::clone::Clone;
use std::sync::Arc;
use std::thread;

#[test]
fn writer_survives_poisoned_lock() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = Arc::new(IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>));
    let w2 = Arc::clone(&w);
    let _ = thread::spawn(move || {
            let _g = w2.serial.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(w.write(EntryId(1), prConsistency(& V, b"")).is_ok());
}
