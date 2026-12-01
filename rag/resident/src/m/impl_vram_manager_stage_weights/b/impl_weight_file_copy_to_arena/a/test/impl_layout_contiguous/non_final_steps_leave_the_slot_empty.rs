use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::g::operation_node::OperationNode;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::floats::floats;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn non_final_steps_leave_the_slot_empty() {
    let (chain, _, _, _) = start(inference_kind(), 3);
    let first = chain.first.unwrap();
    first.set_output(floats(&[1.0])).unwrap();
    let next = first.advance().unwrap();
    next[0].set_output(floats(&[2.0])).unwrap();
    let _ = next[0].advance().unwrap();
    assert_eq!(chain.collector.collect(), Err(ResultErrorChain::MissingResult));
}
