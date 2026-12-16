use crate::a::ring::Ring;
use crate::b::ring_rx::RingRx;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering;

impl<T> RingRx<T> {
    pub(crate) fn pop(&mut self) -> Option<T> {
        let ring = &*self.ring;
        let head = ring.head.load(Ordering::Relaxed);
        let tail = ring.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let item = unsafe {
            (*ring.buf[head % ring.buf.len()].get()).assume_init_read()
        };
        ring.head.store(head + 1, Ordering::Release);
        Some(item)
    }
}
