use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::data_of::data_of;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::floats::floats;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::same_ram::same_ram;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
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
