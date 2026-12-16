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
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn resolve_location_cases() {
    let mut dir = DirHit::default();
    let m = single(vec![fixedHit(& mut dir, 1, 3, 0x10000, 4)]);
    bind(&dir, 1, 1, entryHit(7), true);
    assert_eq!(resolve_location(& m, & dir, Generation(3), SlotKernel(1)), Ok(entryHit(7)));
    assert_eq!(
        resolve_location(& m, & dir, Generation(3), SlotKernel(0)),
        Err(HitResolveError::MissingMapping { generation : Generation(3), slot : SlotKernel(0)
        })
    );
    assert_eq!(
        resolve_location(& m, & dir, Generation(3), SlotKernel(99)),
        Err(HitResolveError::MissingMapping { generation : Generation(3), slot : SlotKernel(99)
        })
    );
    assert_eq!(
        resolve_location(& m, & dir, Generation(9), SlotKernel(1)),
        Err(HitResolveError::StaleGeneration)
    );
    let no_dir = DirHit::default();
    assert_eq!(
        resolve_location(& m, & no_dir, Generation(3), SlotKernel(1)),
        Err(HitResolveError::StaleGeneration)
    );
}
