#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::bind::bind;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::entry_hit::entryHit;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fixed_hit::fixedHit;
use crate::l::resolve_location::resolve_location;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::single::single;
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
