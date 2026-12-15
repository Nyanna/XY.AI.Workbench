use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::log_chain::LogChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_chain::TestTaskChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_chain::claimed_taskChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::context::context;
use crate::i::start_chain::start_chain::start_chain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::steps_chain::stepsChain;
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
