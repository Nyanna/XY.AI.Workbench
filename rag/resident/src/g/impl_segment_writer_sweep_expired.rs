use crate::c::pending_slot::PendingSlot;
use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;
use log::warn;
use std::cmp::PartialOrd;
use std::time::Instant;

impl SegmentWriter {
    /// Drops open (not queued) reservations older than the TTL; runs at most once per interval unless forced.
    pub(crate) fn sweep_expired(st: &mut WriterState, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(st.last_sweep) < st.sweep_interval {
            return;
        }
        st.last_sweep = now;
        let ttl = st.ttl;
        st.pending
            .retain(|slot, p| {
                let expired = !p.queued && now.duration_since(p.reserved_at) >= ttl;
                if expired {
                    warn!("dropping expired reservation of slot {slot}");
                }
                !expired
            });
    }
}
