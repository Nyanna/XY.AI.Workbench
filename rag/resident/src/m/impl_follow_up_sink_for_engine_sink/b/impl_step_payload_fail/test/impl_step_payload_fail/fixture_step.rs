#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::context_type::Context;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_step::TestTaskStep;
use std::sync::Arc;

pub(crate) struct FixtureStep {
    pub(crate) task: TestTaskStep,
    pub(crate) context: Arc<Context>,
}
