use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;
use std::ops::Drop;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

impl<R> Drop for Pin<R> {
    fn drop(&mut self) {
        self.count.0.fetch_sub(1, Ordering::AcqRel);
        if let (Some(tx), Some(region)) = (self.release_tx.take(), self.region.take()) {
            let _ = tx.send(region);
        }
    }
}
