use std::boxed::Box;
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::AtomicUsize;

pub(crate) struct Ring<T> {
    pub(crate) buf: Box<[UnsafeCell<MaybeUninit<T>>]>,
    /// Monotonic count of popped elements; written by the consumer only.
    pub(crate) head: AtomicUsize,
    /// Monotonic count of pushed elements; written by the producer only.
    pub(crate) tail: AtomicUsize,
}
