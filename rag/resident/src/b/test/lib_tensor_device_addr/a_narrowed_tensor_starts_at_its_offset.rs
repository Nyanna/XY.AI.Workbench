use candle_core::DType;
use crate::a::lib_tensor::LibTensor;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use candle_core::Device;
use candle_core::Tensor;

#[test]
fn a_narrowed_tensor_starts_at_its_offset() {
    let gpu = Device::new_cuda(0).unwrap_or_else(|e| panic!("CUDA device 0 is needed: {e}"));
    let full = Tensor::zeros((3, 8), DType::F32, &gpu).unwrap();
    let tail = full.narrow(0, 1, 2).unwrap();
    let base = lib_tensor_device_addr(&LibTensor { tensor: full, borrowed: false }).unwrap();
    let start = lib_tensor_device_addr(&LibTensor { tensor: tail, borrowed: false }).unwrap();
    assert_ne!(base, 0);
    assert_eq!(start - base, 8 * 4);
}
