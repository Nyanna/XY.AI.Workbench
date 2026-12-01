use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn successor_overflow() {
    let s = storeManifest();
    let base = Manifest::from_parts(u64::MAX, Vec::new(), Vec::new());
    assert_eq!(
        s.successor(& base, Vec::new()).unwrap_err(), ManifestError::GenerationOverflow
    );
}
