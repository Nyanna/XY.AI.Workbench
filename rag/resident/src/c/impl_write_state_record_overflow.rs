use crate::a::write_state::WriteState;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

impl WriteState {
    pub(crate) fn record_overflow(&self, boundary: u64, claim_len: u64) {
        self.overflow_flag.store(1, Ordering::Release);
        self.overflow_min.fetch_min(boundary, Ordering::AcqRel);
        self.log_once(boundary, Some(claim_len));
    }
}
