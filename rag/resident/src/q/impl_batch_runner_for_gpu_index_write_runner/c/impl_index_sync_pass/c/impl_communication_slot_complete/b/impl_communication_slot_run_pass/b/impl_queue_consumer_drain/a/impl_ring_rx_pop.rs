use crate::a::ring::Ring;
use crate::b::ring_rx::RingRx;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;

impl<T> RingRx<T> {
    pub(crate) fn pop(&mut self) -> Option<T> {
        let ring = &*self.ring;
        let head = ring.head.load(Relaxed);
        let tail = ring.tail.load(Acquire);
        if head == tail {
            return None;
        }
        let item = unsafe {
            (*ring.buf[head % ring.buf.len()].get()).assume_init_read()
        };
        ring.head.store(head + 1, Release);
        Some(item)
    }
}
