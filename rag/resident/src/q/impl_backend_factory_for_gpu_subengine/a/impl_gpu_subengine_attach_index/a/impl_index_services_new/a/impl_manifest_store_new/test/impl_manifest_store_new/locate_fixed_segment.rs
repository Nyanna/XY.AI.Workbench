#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::a::generation::Generation;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::slot_bytes_hit::SLOT_BYTESHit;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::hit_hit_resolution::hitHitResolution;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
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
