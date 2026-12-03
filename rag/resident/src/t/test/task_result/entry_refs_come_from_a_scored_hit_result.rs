use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::c::task_result::TaskResult;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::task_result::task_result;
use crate::t::task_result_kind::TaskResultKind;
#[test]
fn entry_refs_come_from_a_scored_hit_result() {
    let scored = ScoredHitResult {
        scored_count: 2,
        dropped_count: 0,
        hits: vec![
            HitResult { id : EntryId(3), score : 0.9, stale : true }, HitResult { id :
            EntryId(1), score : 0.5, stale : false },
        ],
    };
    let result = task_result(
            TaskResultKind::EntryRefs,
            StepOutput::Ram(RamData::ScoredHitResult(scored)),
        )
        .unwrap();
    let TaskResult::EntryRefs(ids) = result else {
        panic!("expected entry refs");
    };
    assert_eq!(ids, [EntryId(3), EntryId(1)]);
}
