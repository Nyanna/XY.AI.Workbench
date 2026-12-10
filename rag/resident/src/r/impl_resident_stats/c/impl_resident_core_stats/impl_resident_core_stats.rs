use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::p::resident_core::resident_core::ResidentCore;

impl ResidentCore {
    /// Executed operations per device and operation class since open.
    pub(crate) fn stats(&self) -> DeviceStats {
        self.counters.snapshot()
    }
}
