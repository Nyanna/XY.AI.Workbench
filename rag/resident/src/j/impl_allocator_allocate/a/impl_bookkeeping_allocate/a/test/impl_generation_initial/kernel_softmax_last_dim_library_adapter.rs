use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::run_library::runLibrary;
use candle_core::DType;
use candle_core::Device::Cpu;
use candle_core::Tensor;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Sub;

#[test]
fn kernel_softmax_last_dimLibraryAdapter() {
    let x = cpu_f32(vec![0.0, 0.0, 1.0, 2.0], &[2, 2]);
    let out = runLibrary("softmax_last_dim", &[x]).unwrap();
    assert!(! out[0].is_borrowed());
    let v = bytes_f32(&out[0].to_host_bytes().unwrap());
    let e = 1.0f32.exp();
    let expected = [0.5, 0.5, 1.0 / (1.0 + e), e / (1.0 + e)];
    for (got, want) in v.iter().zip(expected) {
        assert!((got - want).abs() < 1e-5, "{got} vs {want}");
    }
    let empty = LibTensor::from_lib(
        Tensor::zeros((0, 3), DType::F32, &Cpu).unwrap(),
    );
    let out = runLibrary("softmax_last_dim", &[empty]).unwrap();
    assert_eq!(out[0].dims(), & [0, 3]);
    assert!(! out[0].is_borrowed());
}
