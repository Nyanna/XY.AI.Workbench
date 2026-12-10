use crate::a::follow_up_sink::FollowUpSink;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::payload_step::PayloadStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::recording_sink::RecordingSink;
use crate::i::step_payload::StepPayload;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
use std::option::Option;

impl FollowUpSink<u32, PayloadStep> for RecordingSink {
    fn submit(&self, placement: Option<u32>, payload: PayloadStep) {
        self.open_at_submit.lock().unwrap().push(self.context.open_operations());
        self.items.lock().unwrap().push((placement, payload));
    }
}
