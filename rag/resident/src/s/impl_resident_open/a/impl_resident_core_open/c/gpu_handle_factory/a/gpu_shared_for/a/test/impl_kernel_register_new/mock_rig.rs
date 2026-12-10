use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::c::workload::Workload;
use std::ops::Range;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct MockRig {
    pub(crate) launcher: Arc<MockLauncherGpuMeasurer>,
    pub(crate) reference: Workload,
    pub(crate) ns_per_slot: f64,
    pub(crate) last_slots: Mutex<u32>,
    pub(crate) calls: Mutex<Vec<(DType, usize, Range<u32>)>>,
    pub(crate) flushes: AtomicUsize,
    pub(crate) acks: AtomicUsize,
    pub(crate) marks: AtomicU64,
    pub(crate) ack_nothing: AtomicBool,
    pub(crate) scores: Mutex<Option<Result<Vec<f32>, String>>>,
    pub(crate) fail_params: Mutex<Option<String>>,
    pub(crate) fail_flush: Mutex<Option<String>>,
}
