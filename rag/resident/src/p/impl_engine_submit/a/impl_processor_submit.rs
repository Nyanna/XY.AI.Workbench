use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::h::queues::Queues;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::a::task_params::TaskParams;
use crate::g::task_planner::TaskPlanner;
use crate::c::ticket::Ticket;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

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
    pub(crate) fn submit(
        &self,
        data: D,
        params: TaskParams,
        first_kind: Option<ResourceKind>,
    ) -> Task<D, T, E> {
        let task = Task::new(data, params.clone());
        self.queues.task.push(TaskMeta { params, first_kind }, task.clone());
        task
    }
}
