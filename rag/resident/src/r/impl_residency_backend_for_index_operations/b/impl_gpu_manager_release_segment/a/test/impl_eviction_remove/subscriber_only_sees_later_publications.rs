use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::time::Duration;

#[test]
fn subscriber_only_sees_later_publications() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let sub = s.subscribe();
    assert!(sub.try_recv().is_none());
    assert!(sub.recv_timeout(Duration::from_millis(5)).is_none());
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    assert!(sub.recv_timeout(Duration::from_millis(100)).is_some());
}
