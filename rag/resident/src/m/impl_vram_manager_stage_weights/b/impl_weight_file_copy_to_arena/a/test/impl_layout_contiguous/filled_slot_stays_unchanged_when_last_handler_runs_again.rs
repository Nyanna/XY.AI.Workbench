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
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::floats::floats;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::inference_kind::inference_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
use std::result::Result::Ok;

#[test]
fn filled_slot_stays_unchanged_when_last_handler_runs_again() {
    let (chain, _, _, _) = start(inference_kind(), 2);
    let first = chain.first.unwrap();
    first.set_output(floats(&[0.0])).unwrap();
    let mut a = first.advance().unwrap();
    let mut b = first.advance().unwrap();
    let (a, b) = (
        a.pop().unwrap().with_ends_chain(false),
        b.pop().unwrap().with_ends_chain(false),
    );
    a.set_output(floats(&[1.0])).unwrap();
    b.set_output(floats(&[2.0])).unwrap();
    assert!(a.advance().unwrap().is_empty());
    assert!(b.advance().unwrap().is_empty());
    assert_eq!(
        chain.collector.collect(),
        Ok(CollectedResult::Task(TaskResult::Scores(vec![1.0])))
    );
}
