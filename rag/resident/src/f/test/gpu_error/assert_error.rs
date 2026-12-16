use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
