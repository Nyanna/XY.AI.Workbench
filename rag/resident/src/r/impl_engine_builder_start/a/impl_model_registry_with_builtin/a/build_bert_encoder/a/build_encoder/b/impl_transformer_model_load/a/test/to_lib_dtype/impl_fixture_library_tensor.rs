#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::a::lib_tensor::LibTensor;
use candle_core::Device;
use candle_core::Tensor;
use std::clone::Clone;
use std::vec::Vec;

impl FixtureLibrary {
    pub(crate) fn tensor(&self, v: Vec<f32>, shape: &[usize]) -> LibTensor {
            let t = Tensor::from_vec(v, shape, &Device::Cuda(self.device.clone()))
                .unwrap();
            LibTensor::from_lib(t)
        }
}
