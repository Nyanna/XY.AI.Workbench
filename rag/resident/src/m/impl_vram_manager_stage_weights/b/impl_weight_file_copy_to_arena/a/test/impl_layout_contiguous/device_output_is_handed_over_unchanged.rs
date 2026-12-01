use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::e::device_result::DeviceResult;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::data_of::data_of;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::device_output::device_output;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
use std::ops::Index;

#[test]
fn device_output_is_handed_over_unchanged() {
    let (chain, _, _, _) = start(inference_kind(), 2);
    let first = chain.first.unwrap();
    first.set_output(device_output()).unwrap();
    let next = first.advance().unwrap();
    assert!(matches!(data_of(next[0].input()), StepOutput::Device(_)));
}
