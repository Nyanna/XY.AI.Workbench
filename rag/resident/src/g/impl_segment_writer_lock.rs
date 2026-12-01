use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;
use std::sync::MutexGuard;

impl SegmentWriter {
    pub(crate) fn lock(&self) -> MutexGuard<'_, WriterState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
