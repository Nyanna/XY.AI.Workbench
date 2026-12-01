use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct NoWarmUp;
