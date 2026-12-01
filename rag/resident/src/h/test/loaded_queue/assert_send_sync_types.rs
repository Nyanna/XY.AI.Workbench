use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_send_syncTypes<T: Send + Sync + 'static>() {}
