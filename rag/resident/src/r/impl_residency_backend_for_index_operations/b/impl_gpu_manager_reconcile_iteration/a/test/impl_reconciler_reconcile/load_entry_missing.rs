use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
use crate::e::load_entry::load_entry::load_entry;
use std::option::Option::None;

#[test]
fn load_entry_missing() {
    let ix = Scripted::new(&[None]);
    assert_eq!(load_entry(& ix, id(1)), None);
    assert_eq!(ix.log(), vec!["stamp"]);
}
