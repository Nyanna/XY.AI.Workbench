use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bind::bind;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_hit::entryHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::b::transfer::a::transfer_one::a::find_current_location::find_current_location;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fixed_hit::fixedHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::single::single;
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
