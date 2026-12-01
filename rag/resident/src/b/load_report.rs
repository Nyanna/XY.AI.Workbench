use crate::a::device_handle::DeviceHandle;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Snapshot of the load of one sub-engine instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LoadReport {
    pub(crate) kind: ResourceKind,
    pub(crate) device: DeviceHandle,
    /// Entries the sub-engine can accept now.
    pub(crate) capacity: usize,
    /// Smoothed throughput in entries per second. Always finite and >= 0.0.
    pub(crate) throughput: f64,
}

#[cfg(test)]
#[path = "test/load_report.rs"]
mod tests;
