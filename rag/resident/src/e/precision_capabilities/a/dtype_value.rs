use crate::a::d_type::DType;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Capability value name of the type; `None` for types that are never compute types.
pub(crate) fn dtype_value(dtype: DType) -> Option<ValueCapability> {
    match dtype {
        DType::F32 => Some(crate::c::fp32::fp32()),
        DType::F16 => Some(crate::c::fp16::fp16()),
        _ => None,
    }
}
