use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::a::worker_report::WorkerReport;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker::Expand;
use std::default::Default;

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
