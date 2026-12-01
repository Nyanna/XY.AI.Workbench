use crate::a::min_sample_ns::MIN_SAMPLE_NS;
use std::convert::From;

/// Normalized sample in ns per query, never below `MIN_SAMPLE_NS`.
pub(crate) fn sample_ns(total_ns: f64, reps: u32, n: usize) -> f64 {
    let units = f64::from(reps) * n as f64;
    let sample = total_ns / units;
    if sample.is_finite() { sample.max(MIN_SAMPLE_NS) } else { MIN_SAMPLE_NS }
}

#[cfg(test)]
#[path = "test/sample_ns.rs"]
mod tests;
