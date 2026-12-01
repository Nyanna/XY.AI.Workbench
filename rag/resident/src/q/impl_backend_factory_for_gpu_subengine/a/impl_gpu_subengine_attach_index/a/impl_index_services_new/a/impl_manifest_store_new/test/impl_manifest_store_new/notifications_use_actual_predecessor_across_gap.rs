use crate::b::change_event::ChangeEvent;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::c::subscriber::Subscriber;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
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
