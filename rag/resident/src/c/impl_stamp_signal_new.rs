use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl StampSignal {
    pub(crate) fn new(initial: Stamp) -> Arc<StampSignal> {
        Arc::new(StampSignal {
            value: Mutex::new(initial),
            changed: Condvar::new(),
        })
    }
}
