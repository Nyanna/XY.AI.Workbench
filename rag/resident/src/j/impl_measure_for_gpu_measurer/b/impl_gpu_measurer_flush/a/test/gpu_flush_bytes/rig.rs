use crate::d::bench_error::BenchError;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::wcfg::wcfg;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn rig(launcher: &Arc<MockLauncherGpuMeasurer>, ns_per_slot: f64) -> Arc<MockRig> {
    Arc::new(MockRig {
        launcher: launcher.clone(),
        reference: Workload::build(wcfg()).unwrap(),
        ns_per_slot,
        last_slots: Mutex::new(0),
        calls: Mutex::new(Vec::new()),
        flushes: AtomicUsize::new(0),
        acks: AtomicUsize::new(0),
        marks: AtomicU64::new(0),
        ack_nothing: AtomicBool::new(false),
        scores: Mutex::new(None),
        fail_params: Mutex::new(None),
        fail_flush: Mutex::new(None),
    })
}
