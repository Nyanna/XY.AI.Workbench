use std::marker::Send;

pub(crate) fn assert_sendGpu<T: Send>() {}
