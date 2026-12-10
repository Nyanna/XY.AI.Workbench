use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

/// Completes the resident steps a runner executed and counts them on `device`. The queues are
/// the ones the runner's resource claims from; a failed task's pending steps are withdrawn from
/// them.
#[derive(Clone)]
pub(crate) struct StepCloser {
    pub(crate) own: Arc<Queue<OpMeta, ResidentStep, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<OpMeta, ResidentStep, (), ()>>>,
    pub(crate) counters: Arc<DeviceCounters>,
    pub(crate) device: DeviceClass,
}
