use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use candle_core::Device;
use candle_core::Tensor;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn to_host_bytes_all_dtypes() {
    let t = LibTensor::from_lib(
        Tensor::from_vec(vec![1u8, 2, 3], 3, &Device::Cpu).unwrap(),
    );
    assert_eq!(t.to_host_bytes().unwrap(), vec![1, 2, 3]);
    let t = LibTensor::from_lib(
        Tensor::from_vec(vec![- 5i64, 7], 2, &Device::Cpu).unwrap(),
    );
    let expected: Vec<u8> = [-5i64, 7].iter().flat_map(|x| x.to_ne_bytes()).collect();
    assert_eq!(t.to_host_bytes().unwrap(), expected);
    let h = vec![half::f16::from_f32(1.5), half::f16::from_f32(- 2.0)];
    let expected: Vec<u8> = h.iter().flat_map(|x| x.to_ne_bytes()).collect();
    let t = LibTensor::from_lib(Tensor::from_vec(h, 2, &Device::Cpu).unwrap());
    assert_eq!(t.dtype(), Ok(DTypeD::F16));
    assert_eq!(t.to_host_bytes().unwrap(), expected);
    let b = vec![half::bf16::from_f32(3.0)];
    let expected: Vec<u8> = b.iter().flat_map(|x| x.to_ne_bytes()).collect();
    let t = LibTensor::from_lib(Tensor::from_vec(b, 1, &Device::Cpu).unwrap());
    assert_eq!(t.to_host_bytes().unwrap(), expected);
}
