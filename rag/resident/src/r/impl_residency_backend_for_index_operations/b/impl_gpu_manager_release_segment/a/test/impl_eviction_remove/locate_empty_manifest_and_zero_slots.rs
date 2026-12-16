use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::hit_hit_resolution::hitHitResolution;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::single::single;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::variable::variable;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn locate_empty_manifest_and_zero_slots() {
    let dir = DirHit::default();
    let empty = single(vec![]);
    assert_eq!(
        locate(& empty, & dir, hitHitResolution(0, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
    let mut dir = DirHit::default();
    let m = single(vec![variable(& mut dir, 1, 1, 0x2000, & [], 0)]);
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0x2000, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
}
