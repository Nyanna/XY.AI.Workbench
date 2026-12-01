use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
use crate::e::load_entry::load_entry::load_entry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
use std::convert::AsRef;
use std::option::Option::None;

#[test]
fn load_entry_real_index() {
    let (mem, idx) = setupReconcile();
    let s = mem.put(3, 42);
    let got = load_entry(idx.as_ref(), id(3)).unwrap();
    assert_eq!(got.stamp, s);
    assert_eq!(got.payload.vector.to_vec(), vec![42]);
    assert_eq!(load_entry(idx.as_ref(), id(4)), None);
}
