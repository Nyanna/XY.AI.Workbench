use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::d_type::DType;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::e::gpu_dtype::gpu_dtype;
use crate::c::int8::int8;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::ops::Fn;
use std::result::Result::Ok;

#[test]
fn precision_resolution() {
    let with = |axis: AxisCapability, value: ValueCapability| comboGpu("2").with(axis, value).unwrap();
    assert_eq!(gpu_dtype(& comboGpu("2")), Ok(DType::F32));
    assert_eq!(gpu_dtype(& with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16())), Ok(DType::F16));
    assert_eq!(gpu_dtype(& with(crate::c::operands::operands(), crate::c::fp16::fp16())), Ok(DType::F16));
    assert_eq!(gpu_dtype(& with(crate::c::scoring_fn::scoring(), crate::c::fp32::fp32())), Ok(DType::F32));
    let both_same = with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16())
        .with(crate::c::operands::operands(), crate::c::fp16::fp16())
        .unwrap();
    assert_eq!(gpu_dtype(& both_same), Ok(DType::F16));
    let differ = with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16())
        .with(crate::c::operands::operands(), crate::c::fp32::fp32())
        .unwrap();
    assert!(gpu_dtype(& differ).unwrap_err().contains("disagree"));
    let unsupported = with(crate::c::scoring_fn::scoring(), ValueCapability::new("bf16"));
    assert!(gpu_dtype(& unsupported).unwrap_err().contains("scoring"));
    let int8 = with(crate::c::operands::operands(), crate::c::int8::int8());
    assert!(gpu_dtype(& int8).unwrap_err().contains("operands"));
}
