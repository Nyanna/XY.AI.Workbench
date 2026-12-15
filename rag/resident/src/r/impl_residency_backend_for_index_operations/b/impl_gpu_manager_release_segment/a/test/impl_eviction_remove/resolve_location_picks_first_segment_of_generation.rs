use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bind::bind;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_hit::entryHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fixed_hit::fixedHit;
use crate::l::resolve_location::resolve_location;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::single::single;
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn resolve_location_picks_first_segment_of_generation() {
    let mut dir = DirHit::default();
    let first = fixedHit(&mut dir, 1, 3, 0x10000, 2);
    let second = fixedHit(&mut dir, 2, 3, 0x20000, 2);
    bind(&dir, 1, 0, entryHit(1), true);
    bind(&dir, 2, 0, entryHit(2), true);
    let m = single(vec![first, second]);
    assert_eq!(resolve_location(& m, & dir, Generation(3), SlotKernel(0)), Ok(entryHit(1)));
}
