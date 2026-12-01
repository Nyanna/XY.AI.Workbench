use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::log_chain::LogChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_task_chain::TestTaskChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::claimed_task_chain::claimed_taskChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::context::context;
use crate::i::start_chain::start_chain::start_chain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::steps_chain::stepsChain;
use std::clone::Clone;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn start(
    kind: ChainKind,
    count: usize,
) -> (ChainStart<TestOpChain, String, String>, LogChain, Arc<AtomicUsize>, TestTaskChain) {
    let log: LogChain = Arc::new(Mutex::new(Vec::new()));
    let built = Arc::new(AtomicUsize::new(0));
    let task = claimed_taskChain();
    let chain = start_chain(kind, stepsChain(count, &log, &built), context(42), task.clone());
    (chain, log, built, task)
}
