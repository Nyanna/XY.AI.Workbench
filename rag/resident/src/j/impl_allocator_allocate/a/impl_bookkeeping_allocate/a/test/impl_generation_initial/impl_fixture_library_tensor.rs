use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use crate::a::lib_tensor::LibTensor;
use candle_core::Device::Cuda;
use candle_core::Tensor;
use std::clone::Clone;
use std::vec::Vec;

impl FixtureLibrary {
    pub(crate) fn tensor(&self, v: Vec<f32>, shape: &[usize]) -> LibTensor {
            let t = Tensor::from_vec(v, shape, &Cuda(self.device.clone()))
                .unwrap();
            LibTensor::from_lib(t)
        }
}
