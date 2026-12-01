#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved::Moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::loc::loc;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved_fn::moved;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::transfer::transfer;
use std::iter::Iterator;
use std::option::Option::None;

#[test]
fn transfer_not_stale_for_current_generation() {
    let f = moved();
    let locations = [loc(1, 1, 0.8), loc(1, 0, 0.9)];
    let hit_generation = f.newer.generation();
    let r = transfer(&f.newer, None, &f.dir, hit_generation, &locations);
    assert_eq!(r.hits.len(), 2);
    assert!(r.hits.iter().all(| h | ! h.stale));
    assert_eq!(r.discarded, 0);
}
