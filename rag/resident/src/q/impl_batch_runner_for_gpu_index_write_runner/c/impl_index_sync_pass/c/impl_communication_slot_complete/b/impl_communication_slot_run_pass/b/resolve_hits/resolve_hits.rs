use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::g::segment_directory::SegmentDirectory;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::transfer::transfer;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

/// `locate` on `hit_manifest`, then `transfer` with its generation.
pub(crate) fn resolve_hits(
    hit_manifest: &Manifest,
    current: &Manifest,
    previous: Option<&Manifest>,
    dir: &dyn SegmentDirectory,
    hits: &[KernelHit],
) -> ResolutionHit {
    let locations: Vec<HitLocation> = hits
        .iter()
        .filter_map(|&hit| locate(hit_manifest, dir, hit).ok())
        .collect();
    let rejected = hits.len() - locations.len();
    let mut resolution = transfer(
        current,
        previous,
        dir,
        hit_manifest.generation(),
        &locations,
    );
    resolution.discarded += rejected;
    resolution
}
