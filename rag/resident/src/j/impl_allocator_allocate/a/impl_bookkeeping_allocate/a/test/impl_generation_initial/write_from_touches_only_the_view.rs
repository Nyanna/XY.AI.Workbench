use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;
use candle_core::Device::Cpu;
use candle_core::Tensor;

#[test]
fn write_from_touches_only_the_view() {
    let base = Tensor::from_vec(vec![0f32, 1.0, 2.0, 3.0, 4.0, 5.0], 6, &Cpu)
        .unwrap();
    let view = LibTensor::from_lib(base.narrow(0, 2, 2).unwrap());
    view.write_from(&cpu_f32(vec![20.0, 30.0], &[2])).unwrap();
    let all = LibTensor::from_lib(base);
    assert_eq!(
        bytes_f32(& all.to_host_bytes().unwrap()), vec![0.0, 1.0, 20.0, 30.0, 4.0, 5.0]
    );
}
