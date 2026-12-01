use crate::a::pending_flag::PendingFlag;
use std::default::Default;

impl PendingFlag {
    pub(crate) fn new() -> Self {
        PendingFlag::default()
    }
}
