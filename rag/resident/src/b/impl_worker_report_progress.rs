use crate::a::worker_report::WorkerReport;

impl WorkerReport {
    pub(crate) fn progress(&self) -> bool {
        self.operations > 0
    }
}
