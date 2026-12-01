use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use std::collections::HashMap;
use std::sync::RwLockWriteGuard;

impl SegmentWriter {
    pub(crate) fn replaced_write(&self) -> RwLockWriteGuard<'_, HashMap<u32, EntryRef>> {
        self.replaced.write().unwrap_or_else(|e| e.into_inner())
    }
}
