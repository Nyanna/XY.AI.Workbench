use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct MeasureConfig {
    /// Target duration of one probe; must be greater than zero.
    pub(crate) window_ns: u64,
    /// Longest stretch between two interruption checks; must be greater than zero.
    pub(crate) chunk_budget_ns: u64,
    /// Chosen by the caller.
    pub(crate) max_deviation: f64,
    pub(crate) top_k: usize,
}
