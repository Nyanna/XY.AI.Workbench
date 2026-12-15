use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::shape_error::ShapeError::NotMultipleOfDim;

impl RamSource {
    /// Replaces an existing segment; `None` marks an absent slot.
    pub(crate) fn insert_segment(
        &mut self,
        segment: SegmentId,
        slots: Vec<Option<Vec<f32>>>,
    ) -> Result<(), ShapeError> {
        let dim = self.dim as usize;
        for v in slots.iter().flatten() {
            if v.len() % dim != 0 {
                return Err(NotMultipleOfDim {
                    len: v.len(),
                    dim: self.dim,
                });
            }
        }
        let mut offsets = Vec::with_capacity(slots.len());
        let mut running: u64 = 0;
        for slot in &slots {
            offsets.push(running);
            let bytes = slot.as_ref().map_or(0, |v| v.len() as u64 * F32_BYTES);
            running = running.saturating_add(bytes);
        }
        self.offsets.insert(segment, offsets);
        self.segments.insert(segment, slots);
        Ok(())
    }
}

pub(crate) const F32_BYTES: u64 = 4;
