use crate::c::task_result::TaskResult;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::task_result::task_result;
use crate::t::task_result_kind::TaskResultKind;

#[test]
fn embeddings_are_split_by_dim() {
    let output = StepOutput::Ram(RamData::Floats(vec![1.0, 0.0, 0.0, 1.0]));
    let TaskResult::Embeddings(rows) = task_result(TaskResultKind::Embeddings { dim: 2 }, output)
        .unwrap()
    else {
        panic!("expected embeddings");
    };
    assert_eq!(rows, [vec![1.0, 0.0], vec![0.0, 1.0]]);
}
