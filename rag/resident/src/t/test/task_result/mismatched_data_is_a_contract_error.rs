use crate::a::entry_id::EntryId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::task_result::task_result;
use crate::t::task_result_kind::TaskResultKind;

#[test]
fn mismatched_data_is_a_contract_error() {
    let cases = [
        (TaskResultKind::Embeddings { dim: 2 }, RamData::HitList(vec![(EntryId(1), 0.0)])),
        (TaskResultKind::Embeddings { dim: 2 }, RamData::Floats(vec![1.0, 2.0, 3.0])),
        (TaskResultKind::Hits, RamData::Floats(vec![1.0])),
        (TaskResultKind::EntryRefs, RamData::TextList(vec!["x".into()])),
    ];
    for (kind, data) in cases {
        let result = task_result(kind, StepOutput::Ram(data));
        assert!(matches!(result, Err(ResidentTaskError::Contract(_))), "{kind:?}");
    }
}
