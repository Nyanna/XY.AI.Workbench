use std::clone::Clone;
use std::option::Option;
use std::time::Duration;

/// Sizes chunks from the smoothed throughput (slots per second).
#[derive(Debug, Clone)]
pub(crate) struct ChunkSizer {
    pub(crate) min_len: u32,
    pub(crate) max_len: u32,
    pub(crate) target: Duration,
    pub(crate) throughput: Option<f64>,
}
