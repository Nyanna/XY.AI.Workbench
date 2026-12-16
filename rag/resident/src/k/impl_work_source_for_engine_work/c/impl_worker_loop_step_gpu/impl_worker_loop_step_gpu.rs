use crate::h::feed_step::FeedStep;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::k::impl_work_source_for_engine_work::b::feed_report::feed_report;
use crate::k::impl_work_source_for_engine_work::b::feed_until_progress::feed_until_progress;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker::GpuFeed;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker::GpuResults;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::time::Instant;
use std::vec::Vec;

impl WorkerLoop {
    pub(crate) fn step_gpu(
        &mut self,
        now: Instant,
    ) -> (Option<(StageWorker, WorkerReport)>, Vec<ResourceKind>) {
        let handled = self.process_results();
        if handled > 0 {
            let report = WorkerReport {
                operations: 1,
                gpu_results: handled,
                ..WorkerReport::default()
            };
            return (Some((GpuResults, report)), Vec::new());
        }
        let gpu = feed_until_progress(&mut self.gpu_feeds, now);
        if gpu.progress() {
            return (Some(feed_report(GpuFeed, gpu.claimed)), Vec::new());
        }
        let mut idle: Vec<_> = gpu.idle.iter().map(|notice| notice.kind).collect();
        if !idle.contains(&Encoder)
            && self
                .gpu_feeds
                .iter()
                .any(|feed| feed.has_idle_capacity(Encoder))
        {
            idle.push(Encoder);
        }
        (None, idle)
    }
}
