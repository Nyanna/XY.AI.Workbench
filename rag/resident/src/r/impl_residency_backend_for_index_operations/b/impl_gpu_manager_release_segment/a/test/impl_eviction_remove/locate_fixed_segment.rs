use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::a::generation::Generation;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_hit::SLOT_BYTESHit;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fixed_hit::fixedHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::hit_hit_resolution::hitHitResolution;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::single::single;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn locate_fixed_segment() {
    let mut dir = DirHit::default();
    let m = single(vec![fixedHit(& mut dir, 1, 4, 0x10000, 4)]);
    let loc = locate(&m, &dir, hitHitResolution(0x10000 + 2 * SLOT_BYTESHit + 5, 0.5)).unwrap();
    assert_eq!(
        loc, HitLocation { generation : Generation(4), slot : SlotKernel(2), score : 0.5 }
    );
    assert_eq!(locate(& m, & dir, hitHitResolution(0x10000, 1.0)).unwrap().slot, SlotKernel(0));
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0x10000 + 4 * SLOT_BYTESHit - 1, 1.0)).unwrap().slot, SlotKernel(3)
    );
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0x10000 + 4 * SLOT_BYTESHit, 1.0)),
        Err(HitResolveError::SlotOutOfRange)
    );
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0xFFFF, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
}
