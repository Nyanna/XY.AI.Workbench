use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
use crate::e::load_entry::a::max_load_retries::MAX_LOAD_RETRIES;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
use crate::e::load_entry::load_entry::load_entry;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

#[test]
fn load_entry_gives_up_with_first_stamp() {
    let script: Vec<Option<u64>> = (0..18).map(|i| Some(10 + i)).collect();
    let ix = Scripted::new(&script);
    let got = load_entry(&ix, id(1)).unwrap();
    assert_eq!(got.stamp, Stamp(10));
    assert_eq!(got.retries, MAX_LOAD_RETRIES);
    assert_eq!(got.payload.vector.to_vec(), vec![9]);
    let log = ix.log();
    assert_eq!(log.iter().filter(| l | ** l == "read").count(), 9);
    assert_eq!(log.iter().filter(| l | ** l == "stamp").count(), 18);
}
