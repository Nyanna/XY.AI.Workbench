use crate::f::batch_runner::BatchRunner;
use crate::a::chunk_meta::ChunkMeta;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::d::index::Index;
use crate::o::index_memory::IndexMemory;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::meta_error::MetaError;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::d::ram_data::RamData;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shared_bytes::SharedBytes;
use crate::b::slot_ref::SlotRef;
use crate::n::step_closer::StepCloser;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::b::decode_vector::decode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig_fn::index_rigIndexRig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::g::chain_input::ChainInput::Data;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::fs::remove_dir_all;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn host_rows_are_written_into_the_index_store() {
    let rig = index_rigIndexRig("gpu-index-host");
    let (id, meta) = chunk_meta_for(4);
    let row = basis_vector(384, 5);
    let input = Data(Ram(Floats(row.clone())));
    let (step, task) = rig.write_step(TaskId(3), &[(id, meta.clone())], input);
    let (_backend, mut lane) = gpu_laneGpuLane();

    assert_eq!(rig.runner.run(&mut lane, &mut exec_batch(vec![step], None)), Launch::Finished);

    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(id, 0.0)])));
    let index = rig.store.index();
    let payload = index.read(id);
    assert_eq!(decode_vector(index.dtype(), &payload.vector).unwrap(), row);
    assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta));
    assert_eq!(rig.runner.memory.gpu.slot_of(id), None, "the mirror loads host rows on demand");
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::IndexWrite, 1)]
    );
    let _ = remove_dir_all(&rig.dir);
}
