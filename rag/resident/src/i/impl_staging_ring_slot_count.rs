use crate::f::inner_staging::InnerStaging;
use crate::e::slot_staging::SlotStaging;
use crate::g::staging_ring::StagingRing;

impl StagingRing {
    pub(crate) fn slot_count(&self) -> usize {
        self.lock().slots.len()
    }
}
