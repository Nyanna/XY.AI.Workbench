use crate::g::staging_ring::StagingRing;

impl StagingRing {
    pub(crate) fn slot_size(&self) -> usize {
        self.slot_size
    }
}

#[cfg(test)]
#[path = "test/impl_staging_ring_slot_size.rs"]
mod tests;
