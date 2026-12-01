use crate::e::lane::Lane;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::sync_error_manifest::SyncErrorManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::copy_lane::copy_lane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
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
