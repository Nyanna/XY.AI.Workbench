use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::rows_step::rows_step;

#[test]
fn panic_fails_only_its_own_step() {
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![3.0, 4.0])));
    let (first, first_task) = single_step(&data, TaskId(1), OperationKind::Pooling, rows());
    let (second, second_task) = single_step(&data, TaskId(2), OperationKind::Pooling, rows());
    let closer = test_closer();
    closer.run_each(vec![first, second], |step| {
        if step.step.node.task_id == TaskId(1) {
            panic!("broken row");
        }
        rows_step(step, 2)
    });
    let Err(ResidentTaskError::Op { kind, device, reason }) = task_output(&first_task) else {
        panic!("the panicking step must fail with an operation error");
    };
    assert_eq!((kind, device), (OperationKind::Pooling, DeviceKind::Cpu));
    assert!(reason.contains("broken row"), "{reason}");
    assert_eq!(task_output(&second_task), Ok(RamData::Floats(vec![3.0, 4.0])));
    assert_eq!(closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::Pooling, 1)]);
}
