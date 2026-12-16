use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn full_buffer_drops_events_only_for_that_subscriber() {
    let s = ManifestStore::new(StoreConfig {
        subscriber_buffer: 2,
    });
    let slow = s.subscribe();
    let specs: Vec<SegmentSpec> = (0..5).map(|i| specManifest(i, i * 10, 10, 0)).collect();
    let wide = ManifestStore::new(StoreConfig {
        subscriber_buffer: 16,
    });
    let fast = wide.subscribe();
    publish_specs(&s, specs.clone());
    publish_specs(&wide, specs);
    assert_eq!(slow.dropped(), 3);
    assert_eq!(fast.dropped(), 0);
    assert_eq!(std::iter::from_fn(|| slow.try_recv()).count(), 2);
    assert_eq!(std::iter::from_fn(|| fast.try_recv()).count(), 5);
}
