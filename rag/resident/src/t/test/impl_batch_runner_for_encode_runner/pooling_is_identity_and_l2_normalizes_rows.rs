use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::encode_runner::EncodeRunner;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::e5_subengine::e5_subengine;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn pooling_is_identity_and_l2_normalizes_rows() {
    let data = embed_task(&["a", "b"], None);
    let floats = |values: Vec<f32>| ChainInput::Data(StepOutput::Ram(RamData::Floats(values)));
    let rows = vec![3.0, 4.0, 0.0, 0.0];
    let (pool, pool_task) = single_step(&data, TaskId(1), OperationKind::Pooling, floats(rows.clone()));
    let (norm, norm_task) =
        single_step(&data, TaskId(2), OperationKind::L2Normalization, floats(rows.clone()));
    let (ragged, ragged_task) =
        single_step(&data, TaskId(3), OperationKind::L2Normalization, floats(vec![1.0; 3]));
    let (wrong, wrong_task) = single_step(
        &data,
        TaskId(4),
        OperationKind::Tokenization,
        ChainInput::Data(StepOutput::Ram(RamData::TextList(vec!["a".into()]))),
    );
    let runner = EncodeRunner { sub: e5_subengine(), closer: test_closer(), dimension: 2 };
    let mut lane = test_lane();
    for step in [pool, norm, ragged, wrong] {
        runner.run(&mut lane, &mut exec_batch(vec![step], Some(0)));
    }
    assert_eq!(task_output(&pool_task), Ok(RamData::Floats(rows)));
    assert_eq!(task_output(&norm_task), Ok(RamData::Floats(vec![0.6, 0.8, 0.0, 0.0])));
    assert!(matches!(task_output(&ragged_task), Err(ResidentTaskError::Contract(_))));
    assert!(matches!(
        task_output(&wrong_task),
        Err(ResidentTaskError::Op { kind: OperationKind::Tokenization, device: DeviceKind::Cpu, .. })
    ));
    assert_eq!(
        runner.closer.counters.snapshot().ops,
        vec![
            (DeviceClass::Cpu, OpClass::Pooling, 1),
            (DeviceClass::Cpu, OpClass::L2Normalization, 1),
        ]
    );
}
