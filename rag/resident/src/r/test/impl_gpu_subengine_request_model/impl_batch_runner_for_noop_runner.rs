use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::job_subengine::JobSubengine;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::noop_runner::NoopRunner;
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
