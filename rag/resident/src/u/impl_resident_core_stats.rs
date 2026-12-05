use crate::t::device_stats::DeviceStats;
use crate::u::resident_core::ResidentCore;

impl ResidentCore {
    /// Executed operations per device and operation class since open.
    pub(crate) fn stats(&self) -> DeviceStats {
        self.counters.snapshot()
    }
}
