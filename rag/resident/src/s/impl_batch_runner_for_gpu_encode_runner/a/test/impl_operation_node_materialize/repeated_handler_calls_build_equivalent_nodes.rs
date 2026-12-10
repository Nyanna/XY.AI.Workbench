use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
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
fn repeated_handler_calls_build_equivalent_nodes() {
    let (chain, _, built, _) = start(inference_kind(), 2);
    let first = chain.first.unwrap();
    first.set_output(floats(&[1.0])).unwrap();
    let a = first.advance().unwrap();
    let b = first.advance().unwrap();
    assert_eq!(built.load(Ordering::SeqCst), 3);
    assert_eq!(a[0].operation().index, b[0].operation().index);
    assert_eq!(a[0].materialize(), b[0].materialize());
    assert!(same_ram(data_of(a[0].input()), & RamData::Floats(vec![1.0])));
    assert!(same_ram(data_of(b[0].input()), & RamData::Floats(vec![1.0])));
}
