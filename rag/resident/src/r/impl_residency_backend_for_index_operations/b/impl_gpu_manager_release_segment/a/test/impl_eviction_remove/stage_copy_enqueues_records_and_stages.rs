use crate::e::lane::Lane;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::sync_error_manifest::SyncErrorManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::copy_lane::copy_lane;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn stage_copy_enqueues_records_and_stages() {
    let s = storeManifest();
    let ready = Arc::new(AtomicBool::new(false));
    let mut lane = copy_lane(&ready);
    let mut called = false;
    s.stage_copy(
        &mut lane,
        |_| {
                called = true;
                Ok(())
            },
        next_of(&s, vec![specManifest(1, 0, 10, 0)]),
        )
        .unwrap();
    assert!(called);
    assert_eq!(s.staged_count(), 1);
    assert_eq!(s.publish_ready(), 0);
    ready.store(true, SeqCst);
    assert_eq!(s.publish_ready(), 1);
    assert_eq!(s.current().generation(), 1);
}
