use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::v_::V;
use crate::c::verdict::Verdict;
use crate::e::check::check;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::Deref;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use crate::c::verdict::Verdict::Current;
use std::thread::spawn;

#[test]
fn concurrent_writers_end_in_consistent_state() {
    let ix = Arc::new(MemIndexConsistency::new());
    let w = Arc::new(IndexWriter::new(Arc::clone(&ix) as Arc<dyn Index>));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let w = Arc::clone(&w);
            spawn(move || {
                (0..50)
                    .map(|_| w.write(EntryId(1), prConsistency(&V, b"")).unwrap())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all = Vec::new();
    for h in handles {
        all.extend(h.join().unwrap());
    }
    let mut raws: Vec<u64> = all.iter().map(|i| i.stamp.0).collect();
    raws.sort_unstable();
    raws.dedup();
    assert_eq!(raws.len(), 200);
    let current = all.iter().filter(|i| check(&*ix, i) == Current).count();
    assert_eq!(current, 1);
}
