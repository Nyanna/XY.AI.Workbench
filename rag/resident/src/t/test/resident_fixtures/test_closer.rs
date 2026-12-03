use crate::d::queue::Queue;
use crate::t::device_class::DeviceClass;
use crate::t::device_counters::DeviceCounters;
use crate::t::step_closer::StepCloser;
use std::option::Option::Some;
use std::sync::Arc;

pub(crate) fn test_closer() -> StepCloser {
    StepCloser {
        own: Arc::new(Queue::new()),
        shared: Some(Arc::new(Queue::new())),
        counters: Arc::new(DeviceCounters::new()),
        device: DeviceClass::Cpu,
    }
}
