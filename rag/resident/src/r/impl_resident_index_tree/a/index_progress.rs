#[derive(Clone, Copy, Debug, Default)]
pub struct IndexProgress {
    /// Number of candidate paths once discovery is complete.
    pub files_total: Option<usize>,
    /// Candidates examined, including those that yielded no chunks.
    pub files_prepared: usize,
    pub chunks_prepared: usize,
    /// Confirmed overlay writes, not yet persisted.
    pub chunks_written: usize,
}
