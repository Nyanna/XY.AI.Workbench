use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
use std::sync::atomic::Ordering;

#[test]
fn only_the_first_node_is_built_at_start() {
    let (chain, log, built, _) = start(inference_kind(), 3);
    let first = chain.first.unwrap();
    assert_eq!(built.load(Ordering::SeqCst), 1);
    assert_eq!(first.operation().index, 0);
    assert_eq!(first.task_id(), TaskId(42));
    assert!(! first.materialize());
    assert!(first.ends_chain());
    assert!(first.has_continuation());
    assert_eq!(log.lock().unwrap().len(), 1);
}
