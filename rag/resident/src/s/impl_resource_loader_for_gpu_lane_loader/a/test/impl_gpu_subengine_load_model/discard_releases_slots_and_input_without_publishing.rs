use crate::a::abort_step::AbortStep;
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
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::h::pending_write_plan::PendingWritePlan;
use crate::h::planned_operation::PlannedOperation;
use crate::b::region_handle::RegionHandle;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
use crate::i::write_plan_registry::WritePlanRegistry;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig_fn::index_rigIndexRig;
use crate::a::lock::lock;
use std::clone::Clone;
use std::fs;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn discard_releases_slots_and_input_without_publishing() {
    let rig = index_rigIndexRig("gpu-index-discard");
    let (id, meta) = chunk_meta_for(6);
    let input = rig.device_rows(&basis_vector(384, 1));
    let (step, task) = rig.write_step(TaskId(5), &[(id, meta)],
        ChainInput::Data(StepOutput::Device(input.clone())));
    let context = step.step.context().clone();
    let (_backend, mut lane) = gpu_laneGpuLane();
    let mut batch = exec_batch(vec![step], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    rig.runner.discard(&batch);
    for mut step in batch.tasks { step.abort_step(); }
    rig.plans.sweep();
    assert_eq!(task.state(), TaskState::Cancelled);
    assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
    assert!(context.first_error().is_none());
    assert_eq!(context.open_operations(), 0);
    assert_eq!(rig.store.index().stamp(id), None);
    assert_eq!(rig.runner.memory.gpu.slot_of(id), None);
    assert!(lock(&rig.runner.memory.gpu.inner.state).in_flight.is_empty());
    assert!(lock(&rig.runner.pending).is_empty());
    assert!(lock(&rig.plans.plans).is_empty());
    let allocator = rig.workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    assert!(!allocator.bookkeeping.is_live(&input.handle));
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    let _ = fs::remove_dir_all(&rig.dir);
}
