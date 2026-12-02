use crate::t::device_class::DeviceClass;
use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

/// Executed operation counts per device and operation kind, shared by all runners.
pub(crate) struct DeviceCounters {
    /// One counter per entry of `OPERATION_KINDS` for every device that executed an operation.
    pub(crate) devices: RwLock<HashMap<DeviceClass, Vec<AtomicU64>>>,
}
