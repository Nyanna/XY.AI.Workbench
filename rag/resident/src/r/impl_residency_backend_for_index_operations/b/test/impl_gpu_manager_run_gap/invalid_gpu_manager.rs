use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_with::build_with;
use std::sync::Arc;

pub(crate) fn invalidGpuManager(cfg: GpuManagerConfig) -> GpuManagerError {
    build_with(cfg, Arc::new(MissingIndex))
        .err()
        .expect("configuration must be rejected")
}
