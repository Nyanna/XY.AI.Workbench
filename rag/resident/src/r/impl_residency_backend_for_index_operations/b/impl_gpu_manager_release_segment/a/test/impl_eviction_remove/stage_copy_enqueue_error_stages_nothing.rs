use crate::e::lane::Lane;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::sync_error_manifest::SyncErrorManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::copy_lane::copy_lane;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

#[test]
fn stage_copy_enqueue_error_stages_nothing() {
    let s = storeManifest();
    let ready = Arc::new(AtomicBool::new(true));
    let mut lane = copy_lane(&ready);
    let err = s
        .stage_copy(&mut lane, |_| Err("no space".to_string()), next_of(&s, Vec::new()))
        .unwrap_err();
    assert_eq!(err.cause, "no space");
    assert_eq!(s.staged_count(), 0);
}
