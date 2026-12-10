use crate::a::follow_up_sink::FollowUpSink;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::payload_step::PayloadStep;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::queue_sink::QueueSink;
use crate::i::step_payload::StepPayload;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
use crate::c::ticket::Ticket;
use std::option::Option;

impl FollowUpSink<u32, PayloadStep> for QueueSink {
    fn submit(&self, placement: Option<u32>, payload: PayloadStep) {
        self.queue.push(placement.unwrap_or(u32::MAX), payload);
    }
}
