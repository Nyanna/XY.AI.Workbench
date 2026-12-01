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
