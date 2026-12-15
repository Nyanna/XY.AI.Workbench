use crate::d::bench_error::BenchError;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_kernels::GpuKernels;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::kernels::kernels;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu_measurer::laneGpuMeasurer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig::rig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wcfg::wcfg;
use std::boxed::Box;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn construction_checks_lane_dimension_and_config() {
    let launcher = Arc::new(MockLauncherGpuMeasurer::default());
    let build = |workload: Workload, lane: Lane, cfg: MeasureConfig| {
        GpuMeasurer::<
            8,
        >::new(
            workload,
            kernels(&launcher),
            rig(&launcher, 1.0),
            lane,
            cfg,
            Hooks::default(),
        )
    };
    let cpu_lane = Lane::new(
        LaneConfig::preset(Query, CpuHandle),
        Some(Box::new(MockStreamGpuMeasurer)),
    );
    let streamless = Lane::new(
        LaneConfig::preset(Query, GpuHandle(0)),
        None,
    );
    let wl = || Workload::build(wcfg()).unwrap();
    assert!(
        matches!(build(wl(), cpu_lane, MeasureConfig::new(0.1)),
        Err(MeasureError::Capability(_)))
    );
    assert!(
        matches!(build(wl(), streamless, MeasureConfig::new(0.1)),
        Err(MeasureError::Capability(_)))
    );
    let other_dim = Workload::build(WorkloadConfig {
            dim: 16,
            ..wcfg()
        })
        .unwrap();
    assert!(
        matches!(build(other_dim, laneGpuMeasurer(), MeasureConfig::new(0.1)),
        Err(MeasureError::Config(_)))
    );
    let mut cfg = MeasureConfig::new(0.1);
    cfg.window_ns = 0;
    assert!(matches!(build(wl(), laneGpuMeasurer(), cfg), Err(MeasureError::Config(_))));
    let mut cfg = MeasureConfig::new(0.1);
    cfg.chunk_budget_ns = 0;
    assert!(matches!(build(wl(), laneGpuMeasurer(), cfg), Err(MeasureError::Config(_))));
    assert!(
        matches!(build(wl(), laneGpuMeasurer(), MeasureConfig::new(f64::NAN)),
        Err(MeasureError::Config(_)))
    );
    assert!(build(wl(), laneGpuMeasurer(), MeasureConfig::new(0.1)).is_ok());
}
