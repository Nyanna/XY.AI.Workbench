use crate::a::device_addr::DeviceAddr;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::segment_layout::SegmentLayout::Fixed;
use crate::c::segment_layout::SegmentLayout::Variable;

impl SegmentDesc {
    /// Fixed layout ignores `offsets`; variable layout expects the offset table contents.
    pub(crate) fn entry_of(&self, addr: DeviceAddr, offsets: &[u64]) -> Option<u64> {
        if self.entries == 0 || addr < self.base {
            return None;
        }
        let rel = addr - self.base;
        match self.layout {
            Fixed { stride } => {
                if stride == 0 {
                    return None;
                }
                let idx = rel / stride;
                (idx < self.entries).then_some(idx)
            }
            Variable { .. } => {
                if !self.offsets_valid(offsets) {
                    return None;
                }
                let end = *offsets.last()?;
                if rel >= end {
                    return None;
                }
                let covered = offsets.partition_point(|&o| o <= rel);
                let idx = covered.checked_sub(1)?;
                Some(idx as u64)
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_segment_desc_entry_of.rs"]
mod tests;
