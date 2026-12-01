use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_thread_safe<T: Send + Sync + 'static>() {}
