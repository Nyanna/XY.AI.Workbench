use crate::a::batch_limit::BatchLimit;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use std::option::Option;

/// Queues, filter and limit a batch is formed from.
pub(crate) struct BatchSource<'a, M, P> {
    pub(crate) own: &'a Queue<M, P, (), ()>,
    pub(crate) shared: Option<&'a Queue<M, P, (), ()>>,
    pub(crate) filter: &'a PullFilter<M>,
    pub(crate) limit: &'a BatchLimit,
}
