use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::i::manifest::Manifest;
use crate::a::manifest_generation::ManifestGeneration;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::a::find_current_location::find_current_location;
use crate::k::resolve_with_binding::resolve_with_binding;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::vec::Vec;
use crate::b::hit_resolve_error::HitResolveError::StaleGeneration;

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

pub(crate) fn transfer_one(
    current: &Manifest,
    previous: Option<&Manifest>,
    dir: &dyn SegmentDirectory,
    location: &HitLocation,
    stale: bool,
) -> Option<ResolvedHit> {
    let HitLocation { generation, slot, score } = *location;
    let (entry, binding) = resolve_with_binding(current, dir, generation, slot)
        .or_else(|_| match previous {
            Some(prev) => resolve_with_binding(prev, dir, generation, slot),
            None => Err(StaleGeneration),
        })
        .ok()?;
    if binding.states.is_valid(slot)
        || find_current_location(current, dir, entry).is_some()
    {
        Some(ResolvedHit { entry, score, stale })
    } else {
        None
    }
}
