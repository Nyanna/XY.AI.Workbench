use crate::a::notifier_queue::NotifierQueue;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::mem::drop;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering::SeqCst;
use std::time::Duration;
use std::time::Instant;

impl NotifierQueue {
    pub(crate) fn wait_change(&self, seen: u64, timeout: Option<Duration>) -> u64 {
        let current = self.epoch();
        if current != seen || timeout == Some(Duration::ZERO) {
            return current;
        }
        let deadline = timeout.and_then(|t| Instant::now().checked_add(t));
        self.waiters.fetch_add(1, SeqCst);
        let mut guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let result = loop {
            let current = self.epoch();
            if current != seen {
                break current;
            }
            match deadline {
                None => {
                    guard = self.cv.wait(guard).unwrap_or_else(|e| e.into_inner());
                }
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        break current;
                    }
                    guard = self
                        .cv
                        .wait_timeout(guard, deadline - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            }
        };
        drop(guard);
        self.waiters.fetch_sub(1, SeqCst);
        result
    }
}
