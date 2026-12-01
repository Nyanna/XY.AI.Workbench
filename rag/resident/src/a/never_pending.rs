use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct NeverPending;
