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

#[test]
fn steps_count_on_the_closer_device() {
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0])));
    let (mut done, done_task) = single_step(&data, TaskId(1), OperationKind::Pooling, rows());
    let (failing, failing_task) = single_step(&data, TaskId(2), OperationKind::Pooling, rows());
    let mut closer = test_closer();
    closer.device = DeviceClass::Gpu(0);
    closer.close(&mut done, Ok(RamData::Floats(vec![1.0])));
    closer.run_each(vec![failing], |_| panic!("lost the device"));
    assert_eq!(task_output(&done_task), Ok(RamData::Floats(vec![1.0])));
    let Err(ResidentTaskError::Op { device, .. }) = task_output(&failing_task) else {
        panic!("the panicking step must fail with an operation error");
    };
    assert_eq!(device, DeviceKind::Gpu);
    assert_eq!(closer.counters.snapshot().ops, vec![(DeviceClass::Gpu(0), OpClass::Pooling, 1)]);
}
