use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use std::collections::HashMap;
use std::sync::RwLock;

impl DeviceCounters {
    pub(crate) fn new() -> Self {
        Self { devices: RwLock::new(HashMap::new()) }
    }
}

#[cfg(test)]
#[path = "test/impl_device_counters_new.rs"]
mod tests;
