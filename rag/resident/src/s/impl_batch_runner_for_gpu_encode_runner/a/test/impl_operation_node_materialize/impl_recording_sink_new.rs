#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::context_type::Context;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::recording_sink::RecordingSink;
use crate::i::step_payload::StepPayload;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl RecordingSink {
    pub(crate) fn new(context: &Arc<Context>) -> Self {
        Self {
            context: Arc::clone(context),
            items: Mutex::new(Vec::new()),
            open_at_submit: Mutex::new(Vec::new()),
        }
    }
}
