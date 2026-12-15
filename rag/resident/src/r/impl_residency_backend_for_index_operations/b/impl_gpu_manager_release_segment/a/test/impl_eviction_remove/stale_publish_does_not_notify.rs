use crate::b::change_event::ChangeEvent;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn stale_publish_does_not_notify() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let sub = s.subscribe();
    let stale = Manifest::from_parts(1, vec![specManifest(5, 0, 1, 0)], Vec::new());
    assert!(s.publish(stale).is_err());
    assert!(sub.try_recv().is_none());
}
