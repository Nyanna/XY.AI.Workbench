#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::fixed_resolver_engine::FixedResolverEngine;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::h::task_resolver::TaskResolver;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::test_task_engine::TestTaskEngine;
use std::clone::Clone;
use std::string::String;

impl TaskResolver<TaskSpec, StepOutput, String> for FixedResolverEngine {
    fn resolve(&self, _task: &TestTaskEngine, data: &TaskSpec) -> (TaskId, TaskSpec) {
        (TaskId(7), data.clone())
    }
}
