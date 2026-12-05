use crate::t::device_stats::DeviceStats;
use crate::u::resident::Resident;
impl Resident {
    pub fn stats(&self) -> DeviceStats {
        self.core.stats()
    }
}
