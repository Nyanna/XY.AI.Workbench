use crate::i::start_chain::b::chain_start::ChainStart;
use crate::h::collector_chain::CollectorChain;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::string::String;

pub(crate) fn storeChain(chain: &ChainStart<TestOpChain, String, String>, output: StepOutput) {
    *chain.collector.slot.lock().unwrap() = Some(output);
}
