use crate::a::gate_measurement::GateMeasurement;
use crate::h::gpu_kernels::GpuKernels;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::b::hooks::Hooks;
use crate::a::measure_config::MeasureConfig;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct GpuMeasurer<const DIM: usize> {
    pub(crate) workload: Workload,
    pub(crate) kernels: Arc<GpuKernels<DIM>>,
    pub(crate) rig: Arc<dyn GpuRig>,
    pub(crate) cfg: MeasureConfig,
    pub(crate) hooks: Hooks,
    pub(crate) docs: u32,
    pub(crate) gate: GateMeasurement,
    pub(crate) state: Mutex<GpuStateGpu>,
    pub(crate) references: ReferenceCache,
}

#[cfg(test)]
#[path = "test/gpu_measurer.rs"]
mod tests;
