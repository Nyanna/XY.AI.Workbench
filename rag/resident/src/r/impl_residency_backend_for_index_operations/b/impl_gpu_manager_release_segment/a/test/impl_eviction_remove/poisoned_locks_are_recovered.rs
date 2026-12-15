use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::e::retired_manifest::RetiredManifest;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn poisoned_locks_are_recovered() {
    let s = Arc::new(storeManifest());
    let s2 = Arc::clone(&s);
    let _ = spawn(move || {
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
