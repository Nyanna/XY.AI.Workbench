use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::data_of::data_of;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::embedding_kind::embedding_kind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::same_ram::same_ram;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use std::convert::Into;
use crate::d::ram_data::RamData::TextList;

#[test]
fn embedding_input_is_the_text_list() {
    let (chain, _, _, _) = start(embedding_kind(&["a", "b"]), 2);
    let first = chain.first.unwrap();
    let expected = TextList(vec!["a".into(), "b".into()]);
    assert!(same_ram(data_of(first.input()), & expected));
}
