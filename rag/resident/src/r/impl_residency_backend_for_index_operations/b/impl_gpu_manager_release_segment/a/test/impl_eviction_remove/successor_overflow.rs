use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn successor_overflow() {
    let s = storeManifest();
    let base = Manifest::from_parts(u64::MAX, Vec::new(), Vec::new());
    assert_eq!(
        s.successor(& base, Vec::new()).unwrap_err(), ManifestError::GenerationOverflow
    );
}
