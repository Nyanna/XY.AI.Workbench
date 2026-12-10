use crate::i::start_chain::b::chain_start::ChainStart;
use crate::h::collector_chain::CollectorChain;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::string::String;

pub(crate) fn storeChain(chain: &ChainStart<TestOpChain, String, String>, output: StepOutput) {
    *chain.collector.slot.lock().unwrap() = Some(output);
}
