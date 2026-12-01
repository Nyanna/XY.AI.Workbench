use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn publish_rejects_stale_and_equal() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let again = Manifest::from_parts(1, Vec::new(), Vec::new());
    assert_eq!(
        s.publish(again).unwrap_err(), ManifestError::StaleGeneration { current : 1, got
        : 1 }
    );
    let older = Manifest::from_parts(0, Vec::new(), Vec::new());
    assert_eq!(
        s.publish(older).unwrap_err(), ManifestError::StaleGeneration { current : 1, got
        : 0 }
    );
    assert_eq!(s.current().len(), 1);
}
