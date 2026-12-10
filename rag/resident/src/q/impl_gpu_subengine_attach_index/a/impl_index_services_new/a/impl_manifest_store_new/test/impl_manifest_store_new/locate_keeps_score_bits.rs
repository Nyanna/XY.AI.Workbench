#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::hit_hit_resolution::hitHitResolution;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::locate::locate::locate;
#[cfg(test)]
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
use std::default::Default;

#[test]
fn locate_keeps_score_bits() {
    let mut dir = DirHit::default();
    let m = single(vec![fixedHit(& mut dir, 1, 1, 0x10000, 2)]);
    for bits in [0x7fc0_1234u32, 0xff80_0000, 0x8000_0000] {
        let loc = locate(&m, &dir, hitHitResolution(0x10000, f32::from_bits(bits))).unwrap();
        assert_eq!(loc.score.to_bits(), bits);
    }
}
