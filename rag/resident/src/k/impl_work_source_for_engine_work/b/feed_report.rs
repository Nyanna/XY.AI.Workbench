use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::a::worker_report::WorkerReport;
use std::default::Default;

pub(crate) fn feed_report(
    stage: StageWorker,
    claimed: usize,
) -> (StageWorker, WorkerReport) {
    (
        stage,
        WorkerReport {
            operations: 1,
            claimed,
            ..WorkerReport::default()
        },
    )
}
