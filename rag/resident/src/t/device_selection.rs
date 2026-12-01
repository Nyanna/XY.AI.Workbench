#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeviceSelection {
    CpuOnly,
    GpuOnly,
    /// CPU plus every detected GPU.
    #[default]
    Dual,
}

#[cfg(test)]
#[path = "test/device_selection.rs"]
mod tests;
