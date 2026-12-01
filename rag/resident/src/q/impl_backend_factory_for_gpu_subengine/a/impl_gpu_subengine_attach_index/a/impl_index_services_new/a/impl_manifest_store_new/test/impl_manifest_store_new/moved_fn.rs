#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::moved::Moved;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::bind::bind;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::chain_hit::chainHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::entry_hit::entryHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::invalidate::invalidate;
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
