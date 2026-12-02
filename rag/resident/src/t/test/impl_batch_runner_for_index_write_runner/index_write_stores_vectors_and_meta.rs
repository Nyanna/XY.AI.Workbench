use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::device_class::DeviceClass;
use crate::t::index_store::IndexStore;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::index_write_runner::IndexWriteRunner;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::fs;
use std::sync::Arc;

#[test]
fn index_write_stores_vectors_and_meta() {
    let dir = scratch_dir("index-write-runner");
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let (first_id, first_meta) = chunk_meta_for(0);
    let (second_id, second_meta) = chunk_meta_for(1);
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: vec![(first_id, first_meta.encode()), (second_id, second_meta.encode())],
    };
    let data = embed_task(&["a", "b"], Some(request.clone()));
    let mut rows = basis_vector(384, 0);
    rows.extend(basis_vector(384, 5).iter().map(|v| v * 0.5));
    let input = ChainInput::Data(StepOutput::Ram(RamData::Floats(rows.clone())));
    let (step, task) = single_step(&data, TaskId(4), OperationKind::IndexWrite, input);
    let plans = WritePlanRegistry::new();
    plans.insert(TaskId(4), &task, request);
    let runner = IndexWriteRunner {
        store: Arc::clone(&store),
        plans: plans.clone(),
        closer: test_closer(),
        dimension: descriptor.dimension,
    };
    runner.run(&mut test_lane(), &mut exec_batch(vec![step], None));

    assert_eq!(
        task_output(&task),
        Ok(RamData::HitList(vec![(first_id, 0.0), (second_id, 0.0)]))
    );
    assert_eq!(plans.len(), 0);
    let index = store.index();
    for ((id, meta), row) in [(first_id, first_meta), (second_id, second_meta)]
        .into_iter()
        .zip(rows.chunks(384))
    {
        let payload = index.read(id);
        assert_eq!(decode_vector(index.dtype(), &payload.vector).unwrap(), row.to_vec());
        assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta));
    }
    assert_eq!(
        runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Cpu, OpClass::IndexWrite, 1)]
    );
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
