use crate::a::worker_report::WorkerReport;

impl WorkerReport {
    pub(crate) fn absorb(&mut self, other: &WorkerReport) {
        self.operations += other.operations;
        self.gpu_results += other.gpu_results;
        self.claimed += other.claimed;
        self.expanded += other.expanded;
    }
}
