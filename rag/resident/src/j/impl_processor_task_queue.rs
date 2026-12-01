use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::h::queues::Queues;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_queue::TaskQueue;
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
    pub(crate) fn task_queue(&self) -> &TaskQueue<D, T, E> {
        &self.queues.task
    }
}
