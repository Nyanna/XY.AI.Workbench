use crate::a::device_kind::DeviceKind;
use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::index_store::IndexStore;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::index_write_runner::IndexWriteRunner;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::fs;
use std::sync::Arc;

#[test]
fn missing_plan_and_wrong_rows_fail_the_task() {
    let dir = scratch_dir("index-write-runner-errors");
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let (first_id, first_meta) = chunk_meta_for(0);
    let (second_id, second_meta) = chunk_meta_for(1);
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: vec![(first_id, first_meta.encode()), (second_id, second_meta.encode())],
    };
    let data = embed_task(&["a", "b"], Some(request.clone()));
    let one_row = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![0.5; 384])));
    let (unplanned, unplanned_task) = single_step(&data, TaskId(1), OperationKind::IndexWrite, one_row());
    let (short, short_task) = single_step(&data, TaskId(2), OperationKind::IndexWrite, one_row());
    let plans = WritePlanRegistry::new();
    plans.insert(TaskId(2), &short_task, request);
    let runner = IndexWriteRunner {
        store: Arc::clone(&store),
        plans,
        closer: test_closer(),
        dimension: descriptor.dimension,
    };
    runner.run(&mut test_lane(), &mut exec_batch(vec![unplanned, short], None));

    assert!(matches!(
        task_output(&unplanned_task),
        Err(ResidentTaskError::Op { kind: OperationKind::IndexWrite, device: DeviceKind::Cpu, .. })
    ));
    assert!(matches!(task_output(&short_task), Err(ResidentTaskError::Contract(_))));
    assert!(store.index().stamps().is_empty());
    assert!(runner.closer.counters.snapshot().ops.is_empty());
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
