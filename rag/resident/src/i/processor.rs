use crate::d::worker_pool::WorkerPool;
use crate::h::queues::Queues;
use std::sync::Mutex;

pub(crate) struct Processor<D, T, E, O, V, R, OE, PL> {
    pub(crate) planner: PL,
    pub(crate) pool: Mutex<Option<WorkerPool>>,
    pub(crate) queues: Queues<D, T, E, O, V, R, OE>,
}
