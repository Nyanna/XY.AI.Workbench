use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_operation::TestTaskOperation;
use std::default::Default;
use std::string::ToString;

pub(crate) fn new_taskOperation() -> TestTaskOperation {
    Task::new("data".to_string(), TaskParams::default())
}
