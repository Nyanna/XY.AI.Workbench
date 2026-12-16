use std::error::Error;
use std::marker::Send;
use std::marker::Sync;

pub(crate) fn assert_error<E: Error + Send + Sync + 'static>() {}
