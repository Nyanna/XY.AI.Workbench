use crate::a::ring::Ring;
use crate::b::ring_tx::RingTx;
use std::ops::Deref;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;

impl<T> RingTx<T> {
    pub(crate) fn push(&mut self, item: T) -> Result<(), T> {
        let ring = &*self.ring;
        let tail = ring.tail.load(Relaxed);
        let head = ring.head.load(Acquire);
        if tail - head >= ring.buf.len() {
            return Err(item);
        }
        unsafe { (*ring.buf[tail % ring.buf.len()].get()).write(item) };
        ring.tail.store(tail + 1, Release);
        Ok(())
    }
}
