use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use std::collections::HashMap;
use std::sync::RwLockReadGuard;

impl SegmentWriter {
    pub(crate) fn replaced_read(&self) -> RwLockReadGuard<'_, HashMap<u32, EntryRef>> {
        self.replaced.read().unwrap_or_else(|e| e.into_inner())
    }
}
