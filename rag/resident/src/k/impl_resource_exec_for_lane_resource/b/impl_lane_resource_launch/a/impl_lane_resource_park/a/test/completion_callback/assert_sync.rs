use std::marker::Sync;

pub(crate) fn assert_sync<T: Sync>() {}
