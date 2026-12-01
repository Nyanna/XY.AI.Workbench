use std::marker::Send;

pub(crate) fn assert_sendAddons<T: Send>(_: &T) {}
