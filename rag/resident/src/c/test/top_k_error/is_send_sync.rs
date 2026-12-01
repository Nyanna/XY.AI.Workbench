use std::marker::Send;
use std::marker::Sync;

pub(crate) fn is_send_sync<T: Send + Sync>() {}
