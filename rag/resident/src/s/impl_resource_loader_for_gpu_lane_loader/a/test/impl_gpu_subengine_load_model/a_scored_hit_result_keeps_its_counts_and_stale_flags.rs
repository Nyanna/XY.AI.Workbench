use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::hit_top_k::hitTopK;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::n::top_k_step::top_k_step;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::TopK;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn a_scored_hit_result_keeps_its_counts_and_stale_flags() {
    let scored = ScoredHitResult {
        scored_count: 9,
        dropped_count: 3,
        hits: vec![hitTopK(5, 0.2, true), hitTopK(7, 0.9, true), hitTopK(6, 0.9, false), hitTopK(8, f32::NAN, false)],
    };
    let (step, _task) = single_step(
        &search_task(3),
        TaskId(1),
        TopK,
        Data(Ram(RamData::ScoredHitResult(scored))),
    );
    let Ok(RamData::ScoredHitResult(top)) = top_k_step(&step) else {
        panic!("TopK of a scored hit result stays one");
    };
    assert_eq!((top.scored_count, top.dropped_count), (9, 3));
    let hits: Vec<_> = top.hits.iter().map(|h| (h.id, h.stale)).collect();
    assert_eq!(hits, vec![(EntryId(6), false), (EntryId(7), true), (EntryId(5), true)]);
}
