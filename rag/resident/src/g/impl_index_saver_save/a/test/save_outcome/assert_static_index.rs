use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_staticIndex<T: Send + Sync + 'static>() {}
