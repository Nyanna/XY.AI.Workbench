use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_cuda::JobCuda;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::recorder::Recorder;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::launch::Launch::Pending;
use std::sync::atomic::Ordering::SeqCst;

impl BatchRunner<JobCuda> for Recorder {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<JobCuda>,
        result: Result<
            (),
            EventError,
        >,
    ) {
        assert!(result.is_ok());
        self.collects.fetch_add(1, SeqCst);
    }

    fn run(&self, lane: &mut Lane, _batch: &mut ExecBatch<JobCuda>) -> Launch {
        self.runs.fetch_add(1, SeqCst);
        if lane.stream().is_some() {
            self.streams.fetch_add(1, SeqCst);
        }
        Pending
    }
}
