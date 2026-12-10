#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::payload_step::PayloadStep;
use crate::d::queue::Queue;

pub(crate) struct QueueSink {
    pub(crate) queue: Queue<u32, PayloadStep, (), ()>,
}
