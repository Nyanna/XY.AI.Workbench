use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum DeviceSelection {
    CpuOnly,
    GpuOnly,
    /// CPU plus every detected GPU.
    #[default]
    Dual,
}

#[cfg(test)]
#[path = "test/device_selection.rs"]
mod tests;
