use crate::c::capability_set::CapabilitySet;
use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::a::name::Name;
use crate::e::precision_capabilities::a::dtype_value::dtype_value;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::b::scoring_dtypes::scoring_dtypes;
use std::clone::Clone;
use std::iter::Iterator;

/// Operands and scoring axes with the values of all supported types.
pub(crate) fn precision_capabilities(kind: DeviceKind) -> CapabilitySet {
    let mut set = CapabilitySet::new();
    for value in scoring_dtypes(kind).iter().filter_map(|d| dtype_value(*d)) {
        set.add(crate::c::operands::operands(), value.clone());
        set.add(crate::c::scoring_fn::scoring(), value);
    }
    set
}

#[cfg(test)]
#[path = "test/precision_capabilities.rs"]
mod tests;
