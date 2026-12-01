use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TimeProbe {
    /// Normalized time in ns per work unit (per query over the whole document set).
    Time(f64),
    /// A productive task asked for the device; the probe is discarded.
    Interrupted,
}
