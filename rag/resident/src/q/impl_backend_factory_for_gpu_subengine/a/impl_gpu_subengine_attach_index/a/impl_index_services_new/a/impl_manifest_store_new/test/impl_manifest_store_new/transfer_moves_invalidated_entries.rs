#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved::Moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::entry_hit::entryHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::loc::loc;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved_fn::moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::transfer::transfer;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn transfer_moves_invalidated_entries() {
    let f = moved();
    let locations = [loc(1, 0, 0.9), loc(1, 1, 0.8), loc(1, 2, 0.7), loc(1, 0, 0.9)];
    let r = transfer(&f.newer, Some(&f.older), &f.dir, 1, &locations);
    let entries: Vec<_> = r.hits.iter().map(|h| h.entry).collect();
    assert_eq!(entries, vec![entryHit(1), entryHit(2), entryHit(1)]);
    let scores: Vec<_> = r.hits.iter().map(|h| h.score).collect();
    assert_eq!(scores, vec![0.9, 0.8, 0.9]);
    assert!(r.hits.iter().all(| h | h.stale));
    assert_eq!(r.discarded, 1);
    assert_eq!(r.hits.len() + r.discarded, locations.len());
}
