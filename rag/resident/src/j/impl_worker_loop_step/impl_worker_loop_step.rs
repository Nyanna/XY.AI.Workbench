use crate::b::expand_step::ExpandStep;
use crate::h::feed_step::FeedStep;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::a::lock::lock;
use std::boxed::Box;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;
use std::time::Instant;
use std::vec::Vec;

impl WorkerLoop {
    pub(crate) fn step(&mut self, now: Instant) -> Option<(StageWorker, WorkerReport)> {
        let gpu_idle = {
            // Keep the GPU capacity check and pull together, never the CPU batch.
            let turn = Arc::clone(&self.gpu_turn);
            let _guard = lock(&turn);
            let handled = self.process_results();
            if handled > 0 {
                return Some((
                    StageWorker::GpuResults,
                    WorkerReport {
                        operations: 1,
                        gpu_results: handled,
                        ..WorkerReport::default()
                    },
                ));
            }
            let gpu = feed_until_progress(&mut self.gpu_feeds, now);
            if gpu.progress() {
                return Some(feed_report(StageWorker::GpuFeed, gpu.claimed));
            }
            let mut idle: Vec<_> = gpu.idle.iter().map(|notice| notice.kind).collect();
            if !idle.contains(&ResourceKind::Encoder)
                && self.gpu_feeds.iter().any(|feed| feed.has_idle_capacity(ResourceKind::Encoder))
            {
                idle.push(ResourceKind::Encoder);
            }
            idle
        };
        if !gpu_idle.is_empty() && self.expand.expand_with_hints(&gpu_idle) {
            return Some(expanded_report());
        }
        let cpu = feed_until_progress(&mut self.cpu_feeds, now);
        if cpu.progress() {
            return Some(feed_report(StageWorker::CpuFeed, cpu.claimed));
        }
        (gpu_idle.is_empty() && self.expand.expand_next()).then(expanded_report)
    }
}

pub(crate) fn expanded_report() -> (StageWorker, WorkerReport) {
    (
        StageWorker::Expand,
        WorkerReport {
            operations: 1,
            expanded: 1,
            ..WorkerReport::default()
        },
    )
}

pub(crate) fn feed_report(stage: StageWorker, claimed: usize) -> (StageWorker, WorkerReport) {
    (
        stage,
        WorkerReport {
            operations: 1,
            claimed,
            ..WorkerReport::default()
        },
    )
}

pub(crate) fn feed_until_progress(feeds: &mut [Box<dyn FeedStep>], now: Instant) -> IterationOutcome {
    let mut idle = Vec::new();
    for feed in feeds {
        let mut outcome = feed.feed(now);
        if outcome.progress() {
            return outcome;
        }
        idle.append(&mut outcome.idle);
    }
    IterationOutcome {
        idle,
        ..IterationOutcome::default()
    }
}
