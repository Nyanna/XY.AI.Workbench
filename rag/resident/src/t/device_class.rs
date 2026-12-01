#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DeviceClass {
    Cpu,
    /// GPU ordinal.
    Gpu(u32),
}
