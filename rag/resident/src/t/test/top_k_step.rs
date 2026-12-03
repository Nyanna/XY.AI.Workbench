use crate::a::entry_id::EntryId;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::hit_result::HitResult;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::top_k_step::top_k_step;

fn hit(id: u64, score: f32, stale: bool) -> HitResult {
    HitResult { id: EntryId(id), score, stale }
}

#[test]
fn a_scored_hit_result_keeps_its_counts_and_stale_flags() {
    let scored = ScoredHitResult {
        scored_count: 9,
        dropped_count: 3,
        hits: vec![hit(5, 0.2, true), hit(7, 0.9, true), hit(6, 0.9, false), hit(8, f32::NAN, false)],
    };
    let (step, _task) = single_step(
        &search_task(3),
        TaskId(1),
        OperationKind::TopK,
        ChainInput::Data(StepOutput::Ram(RamData::ScoredHitResult(scored))),
    );
    let Ok(RamData::ScoredHitResult(top)) = top_k_step(&step) else {
        panic!("TopK of a scored hit result stays one");
    };
    assert_eq!((top.scored_count, top.dropped_count), (9, 3));
    let hits: Vec<_> = top.hits.iter().map(|h| (h.id, h.stale)).collect();
    assert_eq!(hits, vec![(EntryId(6), false), (EntryId(7), true), (EntryId(5), true)]);
}

#[test]
fn other_data_is_a_contract_error() {
    let (step, _task) = single_step(
        &search_task(3),
        TaskId(2),
        OperationKind::TopK,
        ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0]))),
    );
    assert_eq!(
        top_k_step(&step),
        Err(ResidentTaskError::Contract("TopK expects a hit list".into()))
    );
}
