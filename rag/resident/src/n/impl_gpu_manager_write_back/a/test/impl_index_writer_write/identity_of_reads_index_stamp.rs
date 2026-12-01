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
#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn identity_of_reads_index_stamp() {
    let ix = MemIndexConsistency::new();
    assert_eq!(EntryIdentity::of(& ix, EntryId(1)), None);
    let s = ix.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    assert_eq!(
        EntryIdentity::of(& ix, EntryId(1)), Some(EntryIdentity::new(EntryId(1), s))
    );
}
