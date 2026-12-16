use candle_core::Device::Cpu;
use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::cpu_f32::cpu_f32;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::cpu_u32::cpu_u32;
use candle_core::Tensor;
use std::result::Result::Err;

#[test]
fn write_from_rejects_mismatches() {
    let dst = cpu_f32(vec![0.0; 4], &[2, 2]);
    assert!(
        matches!(dst.write_from(& cpu_f32(vec![0.0; 4], & [4])),
        Err(AdapterError::Mismatch(_)))
    );
    assert!(
        matches!(dst.write_from(& cpu_u32(vec![0; 4], & [2, 2])),
        Err(AdapterError::Mismatch(_)))
    );
    let strided = LibTensor::from_lib(
        Tensor::from_vec(vec![0f32; 6], &[2, 3], &Cpu).unwrap().t().unwrap(),
    );
    assert!(
        matches!(strided.write_from(& cpu_f32(vec![0.0; 6], & [3, 2])),
        Err(AdapterError::Mismatch(_)))
    );
}
