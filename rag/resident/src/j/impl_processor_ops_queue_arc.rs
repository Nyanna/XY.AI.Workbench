use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use crate::e::ops_queue::OpsQueue;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::h::queues::Queues;
use crate::g::task_planner::TaskPlanner;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, O, V, R, OE, PL> Processor<D, T, E, O, V, R, OE, PL>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    O: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static,
    PL: TaskPlanner<D, T, E, O, V>, {
    /// Shareable handle to the same queue `ops_queue` returns.
    pub(crate) fn ops_queue_arc(&self, kind: QueueKind) -> &Arc<OpsQueue<O, V, R, OE>> {
        match kind {
            Cpu => &self.queues.cpu,
            Gpu => &self.queues.gpu,
            Shared => &self.queues.shared,
        }
    }
}
