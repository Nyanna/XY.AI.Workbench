use crate::a::bounds::Bounds;
use crate::b::geometry_max::GeometryMax;
use std::convert::From;
use std::ops::Div;
use crate::a::bounds::Bounds::Fixed;
use crate::a::bounds::Bounds::Variable;

impl GeometryMax<'_> {
    /// (first row, row count) of a validated slot.
    pub(crate) fn rows(&self, slot: u32) -> (usize, usize) {
        match &self.bounds {
            Fixed { tokens_per_entry } => {
                (
                    u64::from(slot).wrapping_mul(*tokens_per_entry) as usize,
                    *tokens_per_entry as usize,
                )
            }
            Variable { offsets, row_bytes } => {
                let i = slot as usize;
                let start = offsets[i] / row_bytes;
                let end = offsets[i + 1] / row_bytes;
                (start as usize, (end - start) as usize)
            }
        }
    }
}
