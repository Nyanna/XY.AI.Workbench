use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
use crate::e::load_entry::load_entry::load_entry;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn load_entry_missing_during_retry() {
    let ix = Scripted::new(&[Some(5), Some(6), None]);
    assert_eq!(load_entry(& ix, id(1)), None);
    let ix = Scripted::new(&[Some(5), None, None]);
    assert_eq!(load_entry(& ix, id(1)), None);
}
