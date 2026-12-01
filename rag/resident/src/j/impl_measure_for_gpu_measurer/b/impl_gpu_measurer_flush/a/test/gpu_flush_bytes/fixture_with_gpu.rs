use crate::d::bench_error::BenchError;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::h::gpu_kernels::GpuKernels;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::lane::Lane;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use crate::a::pending_tasks::PendingTasks;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::kernels::kernels;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::lane_gpu_measurer::laneGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::rig::rig;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::stepping::stepping;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::wcfg::wcfg;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn fixture_withGpu(ns_per_slot: f64, pending: Arc<dyn PendingTasks>) -> FxGpu {
    let launcher = Arc::new(MockLauncherGpuMeasurer::default());
    let rig = rig(&launcher, ns_per_slot);
    let gpu = GpuMeasurer::<
        8,
    >::new(
        Workload::build(wcfg()).unwrap(),
        kernels(&launcher),
        rig.clone(),
        laneGpuMeasurer(),
        MeasureConfig::new(1e-3),
        Hooks {
                clock: stepping(),
                pending,
            },
        )
        .unwrap();
    FxGpu { gpu, rigGpu: rig, launcher }
}
