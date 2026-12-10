#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved::Moved;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::loc::loc;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved_fn::moved;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::transfer::transfer;
use std::option::Option::Some;

#[test]
fn transfer_discards_unknown_generation_and_empty_input() {
    let f = moved();
    let r = transfer(&f.newer, Some(&f.older), &f.dir, 1, &[loc(7, 0, 1.0)]);
    assert_eq!((r.hits.len(), r.discarded), (0, 1));
    let r = transfer(&f.newer, Some(&f.older), &f.dir, 1, &[]);
    assert_eq!((r.hits.len(), r.discarded), (0, 0));
}
