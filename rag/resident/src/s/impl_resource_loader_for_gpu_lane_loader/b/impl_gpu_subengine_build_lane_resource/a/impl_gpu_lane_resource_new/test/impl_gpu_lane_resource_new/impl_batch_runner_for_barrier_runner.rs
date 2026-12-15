use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::barrier_runner::BarrierRunner;
use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::a::lock::lock;
use std::mem::drop;
use std::ops::DerefMut;
use std::result::Result;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use crate::a::launch::Launch::Finished;
use std::sync::atomic::Ordering::SeqCst;

impl BatchRunner<TestPayload> for BarrierRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<TestPayload>,
        _result: Result<(), EventError>,
    ) {}

    fn run(&self, _lane: &mut Lane, _batch: &mut ExecBatch<TestPayload>) -> Launch {
        let mut inside = lock(&self.inside);
        *inside += 1;
        self.all_inside.notify_all();
        let (inside, wait) = self
            .all_inside
            .wait_timeout_while(inside, self.timeout, |n| *n < self.parties)
            .unwrap_or_else(PoisonError::into_inner);
        if !wait.timed_out() {
            self.met.fetch_add(1, SeqCst);
            self.peak_active.fetch_max(self.active.load(SeqCst), SeqCst);
        }
        drop(inside);
        Finished
    }
}
