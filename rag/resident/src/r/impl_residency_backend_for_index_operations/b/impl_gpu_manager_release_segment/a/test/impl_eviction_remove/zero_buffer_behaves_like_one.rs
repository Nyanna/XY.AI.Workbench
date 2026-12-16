use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;

#[test]
fn zero_buffer_behaves_like_one() {
    let s = ManifestStore::new(StoreConfig {
        subscriber_buffer: 0,
    });
    let sub = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    assert!(sub.try_recv().is_some());
}
