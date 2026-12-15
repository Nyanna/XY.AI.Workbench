use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::i::manifest::Manifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::moved::Moved;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bind::bind;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::chain_hit::chainHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_hit::entryHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fixed_hit::fixedHit;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::invalidate::invalidate;
use std::default::Default;

pub(crate) fn moved() -> Moved {
    let mut dir = DirHit::default();
    let s1 = fixedHit(&mut dir, 1, 1, 0x10000, 4);
    let s2 = fixedHit(&mut dir, 2, 2, 0x20000, 4);
    bind(&dir, 1, 0, entryHit(1), true);
    bind(&dir, 1, 1, entryHit(2), true);
    bind(&dir, 1, 2, entryHit(3), true);
    bind(&dir, 2, 1, entryHit(1), true);
    invalidate(&dir, 1, 0);
    invalidate(&dir, 1, 2);
    let mut both = chainHit(vec![vec![s1], vec![s1, s2]]);
    let newer = both.pop().unwrap();
    let older = both.pop().unwrap();
    let only_new = chainHit(vec![vec![s1], vec![s2]]).pop().unwrap();
    Moved {
        dir,
        older,
        newer,
        only_new,
    }
}
