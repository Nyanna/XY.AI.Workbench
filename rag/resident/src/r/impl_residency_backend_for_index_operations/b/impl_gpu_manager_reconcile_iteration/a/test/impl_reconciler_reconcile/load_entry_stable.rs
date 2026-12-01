use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
use crate::e::load_entry::load_entry::load_entry;
use std::option::Option::Some;

#[test]
fn load_entry_stable() {
    let ix = Scripted::new(&[Some(5), Some(5)]);
    let got = load_entry(&ix, id(1)).unwrap();
    assert_eq!(got.stamp, Stamp(5));
    assert_eq!(got.retries, 0);
    assert_eq!(got.payload.vector.to_vec(), vec![1]);
    assert_eq!(ix.log(), vec!["stamp", "read", "stamp"]);
}
