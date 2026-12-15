use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::inference_kind::inference_kind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use crate::g::chain_input::ChainInput::TextPair;

#[test]
fn inference_input_is_the_text_pair_in_order() {
    let (chain, _, _, _) = start(inference_kind(), 1);
    match chain.first.unwrap().input() {
        TextPair(q, p) => assert_eq!((q.as_str(), p.as_str()), ("q", "p")),
        other => panic!("unexpected input {other:?}"),
    }
}
