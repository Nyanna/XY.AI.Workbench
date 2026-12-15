use crate::d::bench_error::BenchError;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::h::gpu_kernels::GpuKernels;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::lane::Lane;
use crate::f::measure::Measure;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::kernels::kernels;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu_measurer::laneGpuMeasurer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig::rig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wcfg::wcfg;
use std::default::Default;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn invalid_top_k_is_a_configuration_error() {
    let launcher = Arc::new(MockLauncherGpuMeasurer::default());
    let mut cfg = MeasureConfig::new(0.1);
    cfg.top_k = 0;
    let gpu = GpuMeasurer::<
        8,
    >::new(
        Workload::build(wcfg()).unwrap(),
        kernels(&launcher),
        rig(&launcher, 1.0),
        laneGpuMeasurer(),
        cfg,
        Hooks::default(),
        )
        .unwrap();
    assert!(
        matches!(gpu.deviation(& comboGpu("2")),
        Err(MeasureError::Bench(BenchError::InvalidConfig { .. })))
    );
}
