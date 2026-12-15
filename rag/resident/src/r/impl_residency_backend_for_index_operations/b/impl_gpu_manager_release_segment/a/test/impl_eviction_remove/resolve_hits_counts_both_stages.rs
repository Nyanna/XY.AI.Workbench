use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::moved::Moved;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_hit::SLOT_BYTESHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_hit::entryHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::hit_hit_resolution::hitHitResolution;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::moved_fn::moved;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::resolve_hits::resolve_hits;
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
