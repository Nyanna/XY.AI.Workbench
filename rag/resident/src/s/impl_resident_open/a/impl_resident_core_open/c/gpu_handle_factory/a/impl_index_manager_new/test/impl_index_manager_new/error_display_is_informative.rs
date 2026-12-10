use crate::a::index_id::IndexId;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_is_informative() {
    assert_eq!(ResidencyErrorResidency::UnknownIndex(idResidency("x")).to_string(), "unknown index: x");
    assert_eq!(ResidencyErrorResidency::Backend("m".into()).to_string(), "backend error: m");
    let _: &dyn std::error::Error = &ResidencyErrorResidency::InvalidSpec;
}
