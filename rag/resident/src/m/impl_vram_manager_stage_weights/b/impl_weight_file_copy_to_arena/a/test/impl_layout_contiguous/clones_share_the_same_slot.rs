use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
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
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::store_chain::storeChain;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn clones_share_the_same_slot() {
    let (chain, _, _, _) = start(inference_kind(), 1);
    let other = chain.collector.clone();
    storeChain(&chain, floats(&[0.5]));
    assert!(other.collect().is_ok());
    assert_eq!(chain.collector.collect(), Err(ResultErrorChain::MissingResult));
}
