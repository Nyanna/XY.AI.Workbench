use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::task_context::TaskContext;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_task_error::ResidentTaskError;
#[test]
fn failure_withdraws_pending_steps_of_the_task() {
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0])));
    let (mut failing, failing_task) = single_step(
        &data,
        TaskId(1),
        OperationKind::Pooling,
        rows(),
    );
    failing.step.context = TaskContext::new(TaskId(1), 3, 2);
    let (pending, _) = single_step(
        &data,
        TaskId(1),
        OperationKind::L2Normalization,
        rows(),
    );
    let (other, _) = single_step(
        &data,
        TaskId(9),
        OperationKind::L2Normalization,
        rows(),
    );
    let closer = test_closer();
    let meta = |id| plan_steps(&data, id).pop().unwrap().meta;
    let _pending = closer.shared.as_ref().unwrap().push(meta(TaskId(1)), pending);
    let _other = closer.own.push(meta(TaskId(9)), other);
    closer
        .run_each(
            vec![failing],
            |_| Err(ResidentTaskError::Contract("bad rows".into())),
        );
    assert_eq!(
        task_output(& failing_task), Err(ResidentTaskError::Contract("bad rows".into()))
    );
    assert!(closer.shared.as_ref().unwrap().take_where(| _ | true).is_none());
    assert!(closer.own.take_where(| m | m.task_id == TaskId(9)).is_some());
    assert!(closer.counters.snapshot().ops.is_empty());
}
