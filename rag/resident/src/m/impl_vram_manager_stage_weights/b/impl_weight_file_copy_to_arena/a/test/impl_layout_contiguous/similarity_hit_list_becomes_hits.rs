use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::ram::ram;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::similarity_kind::similarity_kind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::start::start;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::store_chain::storeChain;
use std::result::Result::Ok;

#[test]
fn similarity_hit_list_becomes_hits() {
    let (chain, _, _, _) = start(similarity_kind(vec![vec![1.0]], 5), 1);
    storeChain(&chain, ram(RamData::HitList(vec![(EntryId(7), 0.9), (EntryId(3), 0.1)])));
    let expected = TaskResult::Hits(
        vec![
            HitResult { id : EntryId(7), score : 0.9, stale : false }, HitResult { id : EntryId(3),
            score : 0.1, stale : false },
        ],
    );
    assert_eq!(chain.collector.collect(), Ok(CollectedResult::Task(expected)));
}
