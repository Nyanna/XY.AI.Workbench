use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_send_syncQuery<T: Send + Sync>() {}
