use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::e::cuda_backend::CudaBackend;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Ok;
use crate::f::step_output::StepOutput::Device;
use crate::g::chain_input::ChainInput::Data;

impl IndexRigIndexRig {
    /// Runs an IndexWrite of `rows` (workspace rows) for `entries` to completion.
    pub(crate) fn write_on_gpu(
        &self,
        id: TaskId,
        entries: &[(EntryId, ChunkMeta)],
        rows: &[f32],
    ) -> (ResidentTaskHandle, DeviceResult) {
        let input = self.device_rows(rows);
        let (step, task) = self
            .write_step(
                id,
                entries,
                Data(Device(input.clone())),
            );
        let (_backend, mut lane) = gpu_laneGpuLane();
        let mut batch = exec_batch(vec![step], None);
        let launched = self.runner.run(&mut lane, &mut batch);
        assert_eq!(launched, Launch::Pending, "{:?}", task.result());
        lane.record_event().unwrap().wait().unwrap();
        self.runner.collect(&mut lane, batch, Ok(()));
        (task, input)
    }
}
