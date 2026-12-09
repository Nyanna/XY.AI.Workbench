use crate::a::expand_step::ExpandStep;
use crate::h::feed_step::FeedStep;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use log::trace;
use std::boxed::Box;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::time::Instant;
use crate::a::lock::lock;
impl WorkerLoop {
    pub(crate) fn step(&mut self, now: Instant) -> Option<(StageWorker, WorkerReport)> {
        let handled = self.process_results();
        if handled > 0 {
            log::trace!("worker loop: gpu results, {handled} lane(s)");
            return Some((
                StageWorker::GpuResults,
                WorkerReport {
                    operations: 1,
                    gpu_results: handled,
                    ..WorkerReport::default()
                },
            ));
        }
        for (stage, feeds) in [
            (StageWorker::GpuFeed, &mut self.gpu_feeds),
            (StageWorker::CpuFeed, &mut self.cpu_feeds),
        ] {
            let (claimed, progress) = feed_until_progress(feeds, now);
            if progress {
                log::trace!("worker loop: {stage:?}, claimed {claimed}");
                return Some((
                    stage,
                    WorkerReport {
                        operations: 1,
                        claimed,
                        ..WorkerReport::default()
                    },
                ));
            }
        }
        let expanded = self.expand_tasks();
        if expanded > 0 {
            log::trace!("worker loop: expanded one task");
            return Some((
                StageWorker::Expand,
                WorkerReport {
                    operations: 1,
                    expanded: expanded,
                    ..WorkerReport::default()
                },
            ));
        }
        log::trace!("worker loop: idle");
        None
    }
    pub(crate) fn dispatch(&mut self, now: Instant) -> bool {
        let Some(gate) = self.dispatch_gate.clone() else {
            return self.step(now).is_some();
        };
        let _turn = lock(&gate);
        let mut worked = self.process_results() > 0;
        while feed_until_progress(&mut self.gpu_feeds, now).1 {
            worked = true;
        }
        for cpu in &mut self.cpu_feeds {
            worked |= cpu.feed_dual_cpu(now).progress();
        }
        worked | (self.expand_tasks() > 0)
    }
    fn expand_tasks(&mut self) -> usize {
        (0..self.expansion_quantum).take_while(|_| self.expand.expand_next()).count()
    }
}
/// Calls the feeds in order and stops after the first one that made progress.
/// Returns the claimed total over the calls made and whether progress was made.
pub(crate) fn feed_until_progress(
    feeds: &mut [Box<dyn FeedStep>],
    now: Instant,
) -> (usize, bool) {
    let mut claimed = 0;
    for feed in feeds.iter_mut() {
        let outcome = feed.feed(now);
        claimed += outcome.claimed;
        if outcome.progress() {
            return (claimed, true);
        }
    }
    (claimed, false)
}
