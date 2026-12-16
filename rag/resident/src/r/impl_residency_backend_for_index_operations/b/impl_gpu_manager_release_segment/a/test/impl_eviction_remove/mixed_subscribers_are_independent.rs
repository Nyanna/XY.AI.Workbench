use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;

#[test]
fn mixed_subscribers_are_independent() {
    let s = ManifestStore::new(StoreConfig {
        subscriber_buffer: 1,
    });
    let a = s.subscribe();
    let b = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    assert_eq!(a.dropped(), 1);
    assert_eq!(b.dropped(), 1);
    assert!(a.try_recv().is_some());
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0), specManifest(3, 20, 10, 0)]);
    assert_eq!(a.dropped(), 1);
    assert_eq!(b.dropped(), 2);
}
