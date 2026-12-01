#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::a::generation::Generation;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::slot_bytes_hit::SLOT_BYTESHit;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::hit_hit_resolution::hitHitResolution;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::variable::variable;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn locate_skips_variable_segment_without_binding() {
    let mut dir = DirHit::default();
    let var = variable(&mut dir, 1, 1, 0x2000, &[100], 100);
    let fix = fixedHit(&mut dir, 2, 2, 0x10000, 2);
    dir.0.remove(&SegmentId(1));
    let m = single(vec![var, fix]);
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0x2000, 1.0)), Err(HitResolveError::SlotOutOfRange)
    );
    let loc = locate(&m, &dir, hitHitResolution(0x10000 + SLOT_BYTESHit, 1.0)).unwrap();
    assert_eq!((loc.generation, loc.slot), (Generation(2), SlotKernel(1)));
}
