use crate::a::compute_capability::ComputeCapability;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DriverLoaderDriver {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) capability: ComputeCapability,
}
