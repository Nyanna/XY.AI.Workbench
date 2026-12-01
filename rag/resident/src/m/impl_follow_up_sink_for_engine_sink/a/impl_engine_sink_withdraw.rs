use crate::l::engine_sink::EngineSink;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::a::task_id::TaskId;
use crate::f::withdraw_pending::withdraw_pending;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Weak;

impl<D, T, E, V, R, OE> EngineSink<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn withdraw(&self, task_id: TaskId) -> usize {
        self.queues
            .iter()
            .filter_map(Weak::upgrade)
            .map(|q| withdraw_pending(&q, |m: &OpMeta| m.task_id == task_id))
            .sum()
    }
}
