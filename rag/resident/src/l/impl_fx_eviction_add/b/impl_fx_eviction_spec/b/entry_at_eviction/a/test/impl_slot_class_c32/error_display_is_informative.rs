use crate::a::index_id::IndexId;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_is_informative() {
    assert_eq!(ResidencyErrorResidency::UnknownIndex(idResidency("x")).to_string(), "unknown index: x");
    assert_eq!(ResidencyErrorResidency::Backend("m".into()).to_string(), "backend error: m");
    let _: &dyn std::error::Error = &ResidencyErrorResidency::InvalidSpec;
}
