use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::i::manifest::Manifest;
use crate::a::manifest_generation::ManifestGeneration;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::g::segment_directory::SegmentDirectory;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::a::transfer_one::transfer_one::transfer_one;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

/// Carries hits of a run on manifest generation `hit_generation` over to `current`.
pub(crate) fn transfer(
    current: &Manifest,
    previous: Option<&Manifest>,
    dir: &dyn SegmentDirectory,
    hit_generation: ManifestGeneration,
    locations: &[HitLocation],
) -> ResolutionHit {
    let stale = hit_generation < current.generation();
    let hits: Vec<ResolvedHit> = locations
        .iter()
        .filter_map(|loc| transfer_one(current, previous, dir, loc, stale))
        .collect();
    ResolutionHit {
        discarded: locations.len() - hits.len(),
        hits,
    }
}
