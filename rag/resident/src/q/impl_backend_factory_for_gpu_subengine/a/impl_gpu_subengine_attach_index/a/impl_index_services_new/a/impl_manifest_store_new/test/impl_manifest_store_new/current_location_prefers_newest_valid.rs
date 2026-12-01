#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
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
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::invalidate::invalidate;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn current_location_prefers_newest_valid() {
    let mut dir = DirHit::default();
    let old = fixedHit(&mut dir, 1, 1, 0x10000, 4);
    let new = fixedHit(&mut dir, 2, 2, 0x20000, 4);
    bind(&dir, 1, 0, entryHit(1), true);
    bind(&dir, 2, 2, entryHit(1), true);
    let m = single(vec![new, old]);
    assert_eq!(
        find_current_location(& m, & dir, entryHit(1)), Some((Generation(2), SlotKernel(2)))
    );
    invalidate(&dir, 2, 2);
    assert_eq!(
        find_current_location(& m, & dir, entryHit(1)), Some((Generation(1), SlotKernel(0)))
    );
    invalidate(&dir, 1, 0);
    assert_eq!(find_current_location(& m, & dir, entryHit(1)), None);
    assert_eq!(find_current_location(& m, & dir, entryHit(5)), None);
}
