use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use candle_core::DType;
use candle_core::Device::Cpu;
use candle_core::Tensor;

#[test]
fn owned_copy_of_scalar_and_empty() {
    let s = LibTensor::from_lib(Tensor::new(4.5f32, &Cpu).unwrap());
    let c = s.to_owned_copy().unwrap();
    assert_eq!(c.dims(), & [] as & [usize]);
    assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![4.5]);
    let e = LibTensor::from_lib(
        Tensor::zeros((0, 3), DType::F32, &Cpu).unwrap(),
    );
    let c = e.to_owned_copy().unwrap();
    assert_eq!(c.dims(), & [0, 3]);
    assert!(c.to_host_bytes().unwrap().is_empty());
    c.write_from(&e).unwrap();
}
