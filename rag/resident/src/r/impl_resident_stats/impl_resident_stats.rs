use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::q::resident::Resident;
use crate::p::resident_core::resident_core::ResidentCore;

impl Resident {
    pub(crate) fn stats(&self) -> DeviceStats {
        self.core.stats()
    }
}
