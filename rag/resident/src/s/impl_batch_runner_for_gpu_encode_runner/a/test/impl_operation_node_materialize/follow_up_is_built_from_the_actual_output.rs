use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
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
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::data_of::data_of;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::floats::floats;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::same_ram::same_ram;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn follow_up_is_built_from_the_actual_output() {
    let (chain, log, built, task) = start(inference_kind(), 3);
    let first = chain.first.unwrap();
    first.set_output(floats(&[7.0, 8.0])).unwrap();
    let next = first.advance().unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(built.load(Ordering::SeqCst), 2);
    let second = &next[0];
    assert_eq!(second.operation().index, 1);
    assert_eq!(second.task_id(), TaskId(42));
    assert!(! second.materialize());
    assert!(second.has_continuation() && second.ends_chain());
    assert!(same_ram(data_of(second.input()), & RamData::Floats(vec![7.0, 8.0])));
    let recorded = log.lock().unwrap();
    assert_eq!(recorded[1].0, 1);
    assert!(same_ram(data_of(& recorded[1].1), & RamData::Floats(vec![7.0, 8.0])));
    assert!(task.result().is_none());
    assert!(chain.collector.collect().is_err());
}
