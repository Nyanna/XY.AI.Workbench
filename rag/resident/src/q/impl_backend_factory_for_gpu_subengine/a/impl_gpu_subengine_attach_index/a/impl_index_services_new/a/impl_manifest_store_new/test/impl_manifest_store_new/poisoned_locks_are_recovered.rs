use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::e::retired_manifest::RetiredManifest;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn poisoned_locks_are_recovered() {
    let s = Arc::new(storeManifest());
    let s2 = Arc::clone(&s);
    let _ = thread::spawn(move || {
            let _g = s2.retire.lock().unwrap();
            let _g2 = s2.staged.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert_eq!(s.staged_count(), 0);
    assert_eq!(s.retired_count(), 0);
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    publish_specs(&s, Vec::new());
    assert_eq!(s.reclaim().len(), 1);
}
