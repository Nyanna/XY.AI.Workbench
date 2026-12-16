use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::e::cuda_backend::CudaBackend;
use crate::l::engine_step::EngineStep;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

impl ScoreRig {
    /// Runs `steps` as one batch on a GPU lane to completion.
    pub(crate) fn run_scoring(&self, steps: Vec<ResidentStep>) {
        let (_backend, mut lane) = gpu_laneGpuLane();
        let tasks: Vec<_> = steps
            .iter()
            .map(|step| step.step.node.task.clone())
            .collect();
        let mut batch = exec_batch(steps, None);
        let launched = self.runner.run(&mut lane, &mut batch);
        let results: Vec<_> = tasks.iter().map(|task| task.result()).collect();
        assert_eq!(launched, Launch::Pending, "{results:?}");
        lane.record_event().unwrap().wait().unwrap();
        self.runner.collect(&mut lane, batch, Ok(()));
    }
}
