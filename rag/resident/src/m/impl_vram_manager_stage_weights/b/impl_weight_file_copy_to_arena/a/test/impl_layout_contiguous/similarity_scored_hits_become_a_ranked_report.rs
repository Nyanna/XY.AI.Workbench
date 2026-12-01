use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::b::report_hit::ReportHit;
use crate::b::result_error_chain::ResultErrorChain;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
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
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn similarity_scored_hits_become_a_ranked_report() {
    let (chain, _, _, _) = start(similarity_kind(vec![vec![1.0]], 2), 1);
    let hit = |id, score| HitResult {
        id: EntryId(id),
        score,
        stale: false,
    };
    let result = ScoredHitResult {
        scored_count: 3,
        dropped_count: 0,
        hits: vec![hit(1, 0.2), hit(2, 0.8), hit(3, 0.5)],
    };
    storeChain(&chain, ram(RamData::ScoredHitResult(result)));
    match chain.collector.collect() {
        Ok(CollectedResult::Report(report)) => {
            assert_eq!(report.task_id, TaskId(42));
            assert_eq!(report.candidate_count, 3);
            let ids: Vec<u64> = report.hits.iter().map(|h| h.entry_id.0).collect();
            assert_eq!(ids, [2, 3]);
            assert_eq!(report.hits[0].source_link.as_deref(), Some("src/2"));
            assert_eq!(report.params.top_k, 2);
        }
        other => panic!("unexpected result {other:?}"),
    }
}
