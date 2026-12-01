use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct WorkloadConfig {
    pub(crate) seed: u64,
    pub(crate) docs: usize,
    pub(crate) dim: usize,
    pub(crate) max_queries: usize,
    pub(crate) top_k: usize,
}
