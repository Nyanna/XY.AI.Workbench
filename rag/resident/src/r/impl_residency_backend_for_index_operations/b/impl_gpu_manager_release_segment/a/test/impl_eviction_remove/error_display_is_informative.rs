use crate::a::index_id::IndexId;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::b::residency_error_residency::ResidencyErrorResidency::InvalidSpec;
use std::convert::Into;
use std::error::Error;
use std::string::ToString;

#[test]
fn error_display_is_informative() {
    assert_eq!(ResidencyErrorResidency::UnknownIndex(idResidency("x")).to_string(), "unknown index: x");
    assert_eq!(ResidencyErrorResidency::Backend("m".into()).to_string(), "backend error: m");
    let _: &dyn Error = &InvalidSpec;
}
