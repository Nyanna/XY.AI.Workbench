use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn as_dyn(backend: &Arc<CudaBackend>) -> Arc<dyn GpuBackendBackend> {
    Arc::clone(backend) as Arc<dyn GpuBackendBackend>
}
