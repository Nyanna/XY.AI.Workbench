use crate::i::step_payload::StepPayload;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
use std::string::String;

pub(crate) type PayloadStep = StepPayload<u32, TestOpStep, u32, String, String, String>;
