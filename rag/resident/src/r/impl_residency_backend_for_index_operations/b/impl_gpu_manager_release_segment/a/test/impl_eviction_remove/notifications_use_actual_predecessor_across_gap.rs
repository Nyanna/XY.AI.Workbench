use crate::b::change_event::ChangeEvent;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn notifications_use_actual_predecessor_across_gap() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let sub = s.subscribe();
    let m = Manifest::from_parts(
        9,
        vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)],
        Vec::new(),
    );
    s.publish(m).unwrap();
    let e = sub.try_recv().unwrap();
    assert_eq!(e.segment_id, SegmentId(2));
    assert_eq!(e.manifest_generation, 9);
    assert!(sub.try_recv().is_none());
}
