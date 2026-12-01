#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::bind::bind;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::entry_hit::entryHit;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::a::find_current_location::find_current_location;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn current_location_ties_and_missing_bindings() {
    let mut dir = DirHit::default();
    let a = fixedHit(&mut dir, 1, 5, 0x10000, 2);
    let b = fixedHit(&mut dir, 2, 5, 0x20000, 2);
    let newer = fixedHit(&mut dir, 3, 9, 0x30000, 2);
    bind(&dir, 1, 0, entryHit(1), true);
    bind(&dir, 2, 1, entryHit(1), true);
    bind(&dir, 3, 0, entryHit(1), true);
    let m = single(vec![a, b, newer]);
    assert_eq!(
        find_current_location(& m, & dir, entryHit(1)), Some((Generation(9), SlotKernel(0)))
    );
    dir.0.remove(&SegmentId(3));
    assert_eq!(
        find_current_location(& m, & dir, entryHit(1)), Some((Generation(5), SlotKernel(1)))
    );
}
