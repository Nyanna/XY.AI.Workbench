use crate::f::batch_runner::BatchRunner;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::o::index_write_runner::IndexWriteRunner;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::meta_error::MetaError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::d::ram_data::RamData;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shared_bytes::SharedBytes;
use crate::n::step_closer::StepCloser;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::b::decode_vector::decode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::convert::Into;
use std::fs::remove_dir_all;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Mul;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn index_write_stores_vectors_and_meta() {
    let dir = scratch_dirScratchDir("index-write-runner");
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
    let input = Data(Ram(Floats(rows.clone())));
    let (step, task) = single_step(&data, TaskId(4), IndexWrite, input);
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
    let _ = remove_dir_all(&dir);
}
