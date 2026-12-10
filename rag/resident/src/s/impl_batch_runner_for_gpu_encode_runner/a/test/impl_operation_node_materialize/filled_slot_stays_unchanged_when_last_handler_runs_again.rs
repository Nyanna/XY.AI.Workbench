use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::g::operation_node::OperationNode;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::floats::floats;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use std::result::Result::Ok;

#[test]
fn filled_slot_stays_unchanged_when_last_handler_runs_again() {
    let (chain, _, _, _) = start(inference_kind(), 2);
    let first = chain.first.unwrap();
    first.set_output(floats(&[0.0])).unwrap();
    let mut a = first.advance().unwrap();
    let mut b = first.advance().unwrap();
    let (a, b) = (
        a.pop().unwrap().with_ends_chain(false),
        b.pop().unwrap().with_ends_chain(false),
    );
    a.set_output(floats(&[1.0])).unwrap();
    b.set_output(floats(&[2.0])).unwrap();
    assert!(a.advance().unwrap().is_empty());
    assert!(b.advance().unwrap().is_empty());
    assert_eq!(
        chain.collector.collect(),
        Ok(CollectedResult::Task(TaskResult::Scores(vec![1.0])))
    );
}
