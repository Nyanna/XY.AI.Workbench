use std::marker::Send;
use std::marker::Sync;
use std::error::Error;

pub(crate) fn assert_error<E: Error + Send + Sync + 'static>() {}
