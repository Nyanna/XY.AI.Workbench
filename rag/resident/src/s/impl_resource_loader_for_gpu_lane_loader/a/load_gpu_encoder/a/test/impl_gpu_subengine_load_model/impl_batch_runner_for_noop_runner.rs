use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::job_subengine::JobSubengine;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::noop_runner::NoopRunner;
use crate::a::launch::Launch::Pending;
use std::result::Result;

impl BatchRunner<JobSubengine> for NoopRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<JobSubengine>,
        _result: Result<
            (),
            EventError,
        >,
    ) {}

    fn run(&self, _lane: &mut Lane, _batch: &mut ExecBatch<JobSubengine>) -> Launch {
        Pending
    }
}
