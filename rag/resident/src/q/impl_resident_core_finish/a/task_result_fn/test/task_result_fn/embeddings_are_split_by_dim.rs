use crate::d::ram_data::RamData;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use crate::q::impl_resident_core_finish::a::task_result_fn::task_result_fn::task_result;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;

#[test]
fn embeddings_are_split_by_dim() {
    let output = Ram(Floats(vec![1.0, 0.0, 0.0, 1.0]));
    let TaskResult::Embeddings(rows) = task_result(TaskResultKind::Embeddings { dim: 2 }, output)
        .unwrap()
    else {
        panic!("expected embeddings");
    };
    assert_eq!(rows, [vec![1.0, 0.0], vec![0.0, 1.0]]);
}
