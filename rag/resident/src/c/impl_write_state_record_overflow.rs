use crate::a::write_state::WriteState;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Release;

impl WriteState {
    pub(crate) fn record_overflow(&self, boundary: u64, claim_len: u64) {
        self.overflow_flag.store(1, Release);
        self.overflow_min.fetch_min(boundary, AcqRel);
        self.log_once(boundary, Some(claim_len));
    }
}
