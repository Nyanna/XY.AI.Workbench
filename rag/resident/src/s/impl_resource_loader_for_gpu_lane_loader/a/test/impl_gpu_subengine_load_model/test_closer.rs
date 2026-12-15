use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use std::option::Option::Some;
use std::sync::Arc;
use crate::a::device_class::DeviceClass::Cpu;

pub(crate) fn test_closer() -> StepCloser {
    StepCloser {
        own: Arc::new(Queue::new()),
        shared: Some(Arc::new(Queue::new())),
        counters: Arc::new(DeviceCounters::new()),
        device: Cpu,
    }
}
