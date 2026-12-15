use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::data_of::data_of;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::same_ram::same_ram;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::similarity_kind::similarity_kind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;

#[test]
fn similarity_queries_are_concatenated_in_order() {
    let kind = similarity_kind(vec![vec![1.0, 2.0], vec![3.0], vec![]], 5);
    let (chain, _, _, _) = start(kind, 1);
    let first = chain.first.unwrap();
    assert!(same_ram(data_of(first.input()), & RamData::Floats(vec![1.0, 2.0, 3.0])));
}
