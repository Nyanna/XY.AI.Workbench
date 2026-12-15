use crate::a::entry_id::EntryId;
use crate::d::ram_data::RamData;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use crate::q::impl_resident_core_finish::a::task_result_fn::task_result_fn::task_result;
use std::convert::Into;
use std::result::Result::Err;
use crate::a::task_result_kind::TaskResultKind::Embeddings;
use crate::a::task_result_kind::TaskResultKind::EntryRefs;
use crate::a::task_result_kind::TaskResultKind::Hits;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;

#[test]
fn mismatched_data_is_a_contract_error() {
    let cases = [
        (Embeddings { dim: 2 }, HitList(vec![(EntryId(1), 0.0)])),
        (Embeddings { dim: 2 }, Floats(vec![1.0, 2.0, 3.0])),
        (Hits, Floats(vec![1.0])),
        (EntryRefs, TextList(vec!["x".into()])),
    ];
    for (kind, data) in cases {
        let result = task_result(kind, Ram(data));
        assert!(matches!(result, Err(ResidentTaskError::Contract(_))), "{kind:?}");
    }
}
