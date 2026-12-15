use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::hit_hit_resolution::hitHitResolution;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::single::single;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::variable::variable;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn locate_near_address_limit() {
    let mut dir = DirHit::default();
    let base = u64::MAX - 1000;
    let m = single(vec![variable(& mut dir, 1, 1, base, & [500], 500)]);
    assert_eq!(
        locate(& m, & dir, hitHitResolution(u64::MAX, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
    assert_eq!(locate(& m, & dir, hitHitResolution(base + 499, 1.0)).unwrap().slot, SlotKernel(0));
    assert_eq!(
        locate(& m, & dir, hitHitResolution(base + 500, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
}
