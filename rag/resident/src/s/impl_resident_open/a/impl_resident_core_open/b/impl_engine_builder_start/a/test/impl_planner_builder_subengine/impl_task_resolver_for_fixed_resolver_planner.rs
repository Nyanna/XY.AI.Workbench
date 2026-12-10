#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::fixed_resolver_planner::FixedResolverPlanner;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::h::task_resolver::TaskResolver;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::test_task_planner::TestTaskPlanner;
use std::clone::Clone;
use std::string::String;

impl TaskResolver<TaskSpec, StepOutput, String> for FixedResolverPlanner {
    fn resolve(&self, _task: &TestTaskPlanner, data: &TaskSpec) -> (TaskId, TaskSpec) {
        (TaskId(7), data.clone())
    }
}
