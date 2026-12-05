use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::barrier_runner::BarrierRunner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use std::result::Result;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

impl BatchRunner<TestPayload> for BarrierRunner {
    fn run(&self, _lane: &mut Lane, _batch: &mut ExecBatch<TestPayload>) -> Launch {
        let mut inside = lock(&self.inside);
        *inside += 1;
        self.all_inside.notify_all();
        let (inside, wait) = self
            .all_inside
            .wait_timeout_while(inside, self.timeout, |n| *n < self.parties)
            .unwrap_or_else(PoisonError::into_inner);
        if !wait.timed_out() {
            self.met.fetch_add(1, Ordering::SeqCst);
            self.peak_active.fetch_max(self.active.load(Ordering::SeqCst), Ordering::SeqCst);
        }
        drop(inside);
        Launch::Finished
    }

    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<TestPayload>,
        _result: Result<(), EventError>,
    ) {}
}
