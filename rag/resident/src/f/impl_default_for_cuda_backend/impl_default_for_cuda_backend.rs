use crate::e::cuda_backend::CudaBackend;
use std::default::Default;

impl Default for CudaBackend {
    fn default() -> Self {
        CudaBackend::new()
    }
}
