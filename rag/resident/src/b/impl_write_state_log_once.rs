use crate::a::write_state::WriteState;
use log::warn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering;

impl WriteState {
    /// Logs only for the caller that flips `logged` from 0 to 1.
    pub(crate) fn log_once(&self, boundary: u64, claim_len: Option<u64>) -> bool {
        if self
            .logged
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        match claim_len {
            Some(len) => {
                log::warn!(
                    "write pointer overflow: capacity {}, boundary {}, claim length {}",
                    self.capacity, boundary, len
                )
            }
            None => {
                log::warn!(
                    "write pointer overflow: capacity {}, boundary {}, claim length unknown",
                    self.capacity, boundary
                )
            }
        }
        true
    }
}
