use crate::a::notifier_queue::NotifierQueue;
use std::cell::UnsafeCell;
use std::option::Option;
use std::result::Result;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU8;

pub(crate) struct Item<M, P, R, E> {
    pub(crate) meta: M,
    pub(crate) state: AtomicU8,
    pub(crate) payload: UnsafeCell<Option<P>>,
    pub(crate) result: UnsafeCell<Option<Result<R, E>>>,
    pub(crate) result_taken: AtomicBool,
    pub(crate) notifier: NotifierQueue,
}
