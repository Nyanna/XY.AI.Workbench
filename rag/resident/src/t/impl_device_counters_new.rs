use crate::t::device_counters::DeviceCounters;
use std::collections::HashMap;
use std::sync::RwLock;

impl DeviceCounters {
    pub(crate) fn new() -> Self {
        Self { devices: RwLock::new(HashMap::new()) }
    }
}
