use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::test_task_planner::TestTaskPlanner;
use std::default::Default;

pub(crate) fn new_taskPlanner(spec: TaskSpec) -> TestTaskPlanner {
    Task::new(
        spec,
        TaskParams {
            priority: 3,
            ..TaskParams::default()
        },
    )
}
