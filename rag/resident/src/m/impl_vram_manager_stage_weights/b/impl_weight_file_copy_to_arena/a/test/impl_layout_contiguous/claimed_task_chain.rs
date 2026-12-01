use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_task_chain::TestTaskChain;
use std::default::Default;
use std::string::ToString;

pub(crate) fn claimed_taskChain() -> TestTaskChain {
    let task = Task::new("data".to_string(), TaskParams::default());
    task.claim().unwrap();
    task
}
