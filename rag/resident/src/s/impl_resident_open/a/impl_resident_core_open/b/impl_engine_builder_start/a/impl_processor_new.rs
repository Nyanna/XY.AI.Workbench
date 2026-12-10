use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::h::queues::Queues;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::g::task_planner::TaskPlanner;
use crate::d::worker_pool::WorkerPool;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;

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
    pub(crate) fn new(planner: PL) -> Arc<Self> {
        Arc::new(Self {
            planner,
            pool: Mutex::new(None),
            queues: Queues {
                task: Queue::new(),
                cpu: Arc::new(Queue::new()),
                gpu: Arc::new(Queue::new()),
                shared: Arc::new(Queue::new()),
            },
        })
    }
}

#[cfg(test)]
#[path = "test/impl_processor_new.rs"]
mod tests;
