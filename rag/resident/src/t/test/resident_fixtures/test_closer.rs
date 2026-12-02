use crate::d::queue::Queue;
use crate::t::cpu_step_closer::CpuStepCloser;
use crate::t::device_counters::DeviceCounters;
use std::sync::Arc;

pub(crate) fn test_closer() -> CpuStepCloser {
    CpuStepCloser {
        own: Arc::new(Queue::new()),
        shared: Some(Arc::new(Queue::new())),
        counters: Arc::new(DeviceCounters::new()),
    }
}
