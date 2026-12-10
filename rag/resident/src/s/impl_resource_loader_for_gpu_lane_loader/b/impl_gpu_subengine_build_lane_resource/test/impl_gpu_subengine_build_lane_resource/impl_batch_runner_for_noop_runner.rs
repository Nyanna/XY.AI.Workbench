use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::noop_runner::NoopRunner;
use std::result::Result;

impl BatchRunner<JobSubengine> for NoopRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<JobSubengine>,
        _result: Result<
            (),
            crate::b::event_error::EventError,
        >,
    ) {}

    fn run(&self, _lane: &mut Lane, _batch: &mut ExecBatch<JobSubengine>) -> Launch {
        Launch::Pending
    }
}
