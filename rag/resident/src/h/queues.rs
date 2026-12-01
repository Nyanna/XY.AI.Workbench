use crate::e::ops_queue::OpsQueue;
use crate::g::task_queue::TaskQueue;
use std::sync::Arc;

pub(crate) struct Queues<D, T, E, O, V, R, OE> {
    pub(crate) task: TaskQueue<D, T, E>,
    pub(crate) cpu: Arc<OpsQueue<O, V, R, OE>>,
    pub(crate) gpu: Arc<OpsQueue<O, V, R, OE>>,
    pub(crate) shared: Arc<OpsQueue<O, V, R, OE>>,
}
