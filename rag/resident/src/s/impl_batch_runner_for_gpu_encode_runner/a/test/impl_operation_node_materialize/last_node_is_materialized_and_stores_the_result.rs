use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::floats::floats;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::run_chain::run_chain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn last_node_is_materialized_and_stores_the_result() {
    let (chain, _, built, task) = start(inference_kind(), 3);
    let nodes = run_chain(
        chain.first.unwrap(),
        &[floats(&[1.0]), floats(&[2.0]), floats(&[3.0, 4.0])],
    );
    assert_eq!(nodes.len(), 3);
    assert_eq!(built.load(Ordering::SeqCst), 3);
    let flags: Vec<bool> = nodes.iter().map(|n| n.materialize()).collect();
    assert_eq!(flags, [false, false, true]);
    assert!(nodes.iter().all(| n | n.task_id() == TaskId(42)));
    match task.result() {
        Some(Ok(StepOutput::Ram(RamData::Floats(v)))) => assert_eq!(v, & vec![3.0, 4.0]),
        _ => panic!("task not completed with the last output"),
    }
    assert_eq!(
        chain.collector.collect(), Ok(CollectedResult::Task(TaskResult::Scores(vec![3.0,
        4.0])))
    );
}
