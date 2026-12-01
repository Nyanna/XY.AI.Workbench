use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;
use std::time::Duration;

pub(crate) fn set_expiry(w: &SegmentWriter, ttl: Duration, interval: Duration) {
    let mut st = w.lock();
    st.ttl = ttl;
    st.sweep_interval = interval;
}
