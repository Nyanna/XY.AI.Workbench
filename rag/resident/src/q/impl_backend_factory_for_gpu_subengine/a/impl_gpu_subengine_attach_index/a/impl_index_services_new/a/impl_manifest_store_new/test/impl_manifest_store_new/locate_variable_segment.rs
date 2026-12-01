#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::hit_hit_resolution::hitHitResolution;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::variable::variable;
use std::default::Default;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn locate_variable_segment() {
    let mut dir = DirHit::default();
    let m = single(vec![variable(& mut dir, 1, 2, 0x2000, & [100, 0, 50, 200], 400)]);
    let slot_at = |offset: u64| {
        locate(&m, &dir, hitHitResolution(0x2000 + offset, 0.25)).map(|l| l.slot)
    };
    assert_eq!(slot_at(0), Ok(SlotKernel(0)));
    assert_eq!(slot_at(99), Ok(SlotKernel(0)));
    assert_eq!(slot_at(100), Ok(SlotKernel(2)));
    assert_eq!(slot_at(149), Ok(SlotKernel(2)));
    assert_eq!(slot_at(150), Ok(SlotKernel(3)));
    assert_eq!(slot_at(349), Ok(SlotKernel(3)));
    assert_eq!(slot_at(350), Err(HitResolveError::SlotOutOfRange));
    assert_eq!(slot_at(399), Err(HitResolveError::SlotOutOfRange));
    assert_eq!(slot_at(400), Err(HitResolveError::SlotOutOfRange));
    assert_eq!(
        locate(& m, & dir, hitHitResolution(0x1FFF, 0.0)), Err(HitResolveError::SlotOutOfRange)
    );
}
