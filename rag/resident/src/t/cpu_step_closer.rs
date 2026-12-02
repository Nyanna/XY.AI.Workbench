use crate::d::queue::Queue;
use crate::h::op_meta::OpMeta;
use crate::t::device_counters::DeviceCounters;
use crate::t::resident_engine_types::ResidentStep;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

/// Completes the resident steps a CPU runner executed and counts the executed operations.
/// The queues are the ones the runner's resource claims from; a failed task's pending steps
/// are withdrawn from them.
#[derive(Clone)]
pub(crate) struct CpuStepCloser {
    pub(crate) own: Arc<Queue<OpMeta, ResidentStep, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<OpMeta, ResidentStep, (), ()>>>,
    pub(crate) counters: Arc<DeviceCounters>,
}
