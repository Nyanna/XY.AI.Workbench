use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use crate::q::impl_resident_core_finish::a::task_result_fn::task_result_fn::task_result;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;

#[test]
fn hit_lists_become_entry_refs_and_hits() {
    let hits = vec![(EntryId(7), 0.9), (EntryId(3), 0.5)];
    let refs = task_result(TaskResultKind::EntryRefs, Ram(HitList(hits.clone())))
        .unwrap();
    let TaskResult::EntryRefs(ids) = refs else {
        panic!("expected entry refs");
    };
    assert_eq!(ids, [EntryId(7), EntryId(3)]);
    let TaskResult::Hits(found) = task_result(
            TaskResultKind::Hits,
            Ram(HitList(hits)),
        )
        .unwrap() else {
        panic!("expected hits");
    };
    let found: Vec<_> = found.iter().map(|h| (h.id, h.score, h.stale)).collect();
    assert_eq!(found, [(EntryId(7), 0.9, false), (EntryId(3), 0.5, false)]);
}
