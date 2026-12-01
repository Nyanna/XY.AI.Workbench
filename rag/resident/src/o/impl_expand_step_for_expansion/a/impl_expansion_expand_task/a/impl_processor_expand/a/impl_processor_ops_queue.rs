use crate::e::ops_queue::OpsQueue;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::g::task_planner::TaskPlanner;
use std::marker::Send;
use std::marker::Sync;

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
    pub(crate) fn ops_queue(&self, kind: QueueKind) -> &OpsQueue<O, V, R, OE> {
        self.ops_queue_arc(kind)
    }
}
