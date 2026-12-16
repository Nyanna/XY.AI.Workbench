use crate::c::segment_layout::SegmentLayout::Fixed;
use crate::c::segment_layout::SegmentLayout::Variable;
use crate::d::segment_desc::SegmentDesc;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

impl SegmentDesc {
    /// Variable layout: `offsets.len() == entries + 1` and non-decreasing. Fixed: always true.
    pub(crate) fn offsets_valid(&self, offsets: &[u64]) -> bool {
        match self.layout {
            Fixed { .. } => true,
            Variable { .. } => {
                let expected = match self.entries.checked_add(1) {
                    Some(n) => n,
                    None => return false,
                };
                offsets.len() as u64 == expected && offsets.windows(2).all(|w| w[0] <= w[1])
            }
        }
    }
}
