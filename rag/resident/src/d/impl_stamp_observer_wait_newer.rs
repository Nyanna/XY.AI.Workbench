use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::cmp::PartialOrd;
use std::ops::Add;
use std::ops::Deref;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::time::Duration;
use std::time::Instant;

impl StampObserver {
    /// Blocks until the signal exceeds the last seen stamp, or the timeout elapses.
    pub(crate) fn wait_newer(&mut self, timeout: Option<Duration>) -> Option<Stamp> {
        let deadline = timeout.map(|t| Instant::now() + t);
        let mut guard = self.signal.value.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if *guard > self.seen {
                self.seen = *guard;
                return Some(self.seen);
            }
            match deadline {
                None => {
                    guard = self
                        .signal
                        .changed
                        .wait(guard)
                        .unwrap_or_else(|e| e.into_inner());
                }
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        return None;
                    }
                    guard = self
                        .signal
                        .changed
                        .wait_timeout(guard, deadline - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            }
        }
    }
}
