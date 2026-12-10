use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::embedding_kind::embedding_kind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::floats::floats;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::store_chain::storeChain;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn embedding_with_empty_values_gives_empty_vectors() {
    let (chain, _, _, _) = start(embedding_kind(&["a", "b"]), 1);
    storeChain(&chain, floats(&[]));
    assert_eq!(
        chain.collector.collect(),
        Ok(CollectedResult::Task(TaskResult::Embeddings(vec![Vec::new(), Vec::new()])))
    );
}
