use crate::b::expand_step::ExpandStep;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::k::impl_work_source_for_engine_work::b::feed_report::feed_report;
use crate::k::impl_work_source_for_engine_work::b::feed_until_progress::feed_until_progress;
use std::default::Default;
use std::option::Option::Some;
use std::option::Option;
use std::time::Instant;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker::CpuFeed;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker::Expand;

impl WorkerLoop {
    pub(crate) fn step_general(
        &mut self,
        now: Instant,
        gpu_idle: &[ResourceKind],
    ) -> Option<(StageWorker, WorkerReport)> {
        if !gpu_idle.is_empty() && self.expand.expand_with_hints(gpu_idle) {
            return Some(expanded_report());
        }
        let cpu = feed_until_progress(&mut self.cpu_feeds, now);
        if cpu.progress() {
            return Some(feed_report(CpuFeed, cpu.claimed));
        }
        (gpu_idle.is_empty() && self.expand.expand_next()).then(expanded_report)
    }
}

pub(crate) fn expanded_report() -> (StageWorker, WorkerReport) {
    (
        Expand,
        WorkerReport {
            operations: 1,
            expanded: 1,
            ..WorkerReport::default()
        },
    )
}
