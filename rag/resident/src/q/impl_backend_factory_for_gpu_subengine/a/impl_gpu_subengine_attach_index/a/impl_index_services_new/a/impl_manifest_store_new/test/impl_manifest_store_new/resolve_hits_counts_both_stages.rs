#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved::Moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::slot_bytes_hit::SLOT_BYTESHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::entry_hit::entryHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::hit_hit_resolution::hitHitResolution;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved_fn::moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::resolve_hits::resolve_hits;
use std::iter::Iterator;
use std::option::Option::None;
use std::vec::Vec;

#[test]
fn resolve_hits_counts_both_stages() {
    let f = moved();
    let hits = [
        hitHitResolution(0x10000 + 10, 0.9),
        hitHitResolution(0x10000 + SLOT_BYTESHit, 0.8),
        hitHitResolution(0x90000, 0.6),
        hitHitResolution(0x10000 + 2 * SLOT_BYTESHit, 0.7),
    ];
    let r = resolve_hits(&f.older, &f.newer, None, &f.dir, &hits);
    let entries: Vec<_> = r.hits.iter().map(|h| h.entry).collect();
    assert_eq!(entries, vec![entryHit(1), entryHit(2)]);
    assert!(r.hits.iter().all(| h | h.stale));
    assert_eq!(r.discarded, 2);
    assert_eq!(r.hits.len() + r.discarded, hits.len());
    let r = resolve_hits(&f.newer, &f.newer, None, &f.dir, &hits);
    assert!(r.hits.iter().all(| h | ! h.stale));
}
