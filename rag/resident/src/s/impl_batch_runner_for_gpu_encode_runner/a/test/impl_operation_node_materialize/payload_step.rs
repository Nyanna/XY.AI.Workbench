use crate::i::step_payload::StepPayload;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
use std::string::String;

pub(crate) type PayloadStep = StepPayload<u32, TestOpStep, u32, String, String, String>;
