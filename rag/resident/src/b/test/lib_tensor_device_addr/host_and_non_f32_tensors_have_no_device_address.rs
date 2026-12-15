use crate::a::lib_tensor::LibTensor;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use candle_core::Device;
use candle_core::Tensor;
use candle_core::DType;
use candle_core::Device::Cpu;

#[test]
fn host_and_non_f32_tensors_have_no_device_address() {
    let host = Tensor::zeros((2, 4), DType::F32, &Cpu).unwrap();
    let host = LibTensor { tensor: host, borrowed: false };
    assert!(lib_tensor_device_addr(&host).is_err());
    let gpu = Device::new_cuda(0).unwrap_or_else(|e| panic!("CUDA device 0 is needed: {e}"));
    let half = Tensor::zeros((2, 4), DType::F16, &gpu).unwrap();
    assert!(lib_tensor_device_addr(&LibTensor { tensor: half, borrowed: false }).is_err());
    let wide = Tensor::zeros((4, 2), DType::F32, &gpu).unwrap().t().unwrap();
    assert!(lib_tensor_device_addr(&LibTensor { tensor: wide, borrowed: false }).is_err());
}
