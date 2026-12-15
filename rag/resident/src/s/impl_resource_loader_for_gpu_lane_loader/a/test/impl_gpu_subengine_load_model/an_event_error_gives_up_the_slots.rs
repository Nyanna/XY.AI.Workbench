use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::f::batch_runner::BatchRunner;
use crate::e::bookkeeping::Bookkeeping;
use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::device_result::DeviceResult;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::index::Index;
use crate::o::index_memory::IndexMemory;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig_fn::index_rigIndexRig;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use std::clone::Clone;
use std::convert::Into;
use std::fs;
use std::option::Option::None;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::f::step_output::StepOutput::Device;
use crate::g::chain_input::ChainInput::Data;
use std::fs::remove_dir_all;

#[test]
fn an_event_error_gives_up_the_slots() {
    let rig = index_rigIndexRig("gpu-index-event-error");
    let (id, meta) = chunk_meta_for(6);
    let input = rig.device_rows(&basis_vector(384, 1));
    let (step, task) = rig
        .write_step(
            TaskId(5),
            &[(id, meta)],
            Data(Device(input.clone())),
        );
    let (_backend, mut lane) = gpu_laneGpuLane();
    let mut batch = exec_batch(vec![step], None);
    let launched = rig.runner.run(&mut lane, &mut batch);
    assert_eq!(launched, Launch::Pending, "{:?}", task.result());
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError {
        device: GpuHandle(0),
        cause: "device lost".into(),
    };
    rig.runner.collect(&mut lane, batch, Err(failure));
    assert_eq!(
        task_output(& task), Err(ResidentTaskError::Op { kind :
        OperationKind::IndexWrite, device : DeviceKind::GpuKind, reason : "device lost"
        .into(), })
    );
    assert_eq!(rig.store.index().stamp(id), None);
    let gpu = &rig.runner.memory.gpu;
    assert_eq!(gpu.slot_of(id), None);
    assert!(lock(& gpu.inner.state).in_flight.is_empty());
    assert!(rig.runner.pending.lock().unwrap().is_empty());
    let allocator = rig.workspace.allocators.allocator(Workspace).unwrap();
    assert!(! allocator.bookkeeping.is_live(& input.handle));
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    let _ = remove_dir_all(&rig.dir);
}
