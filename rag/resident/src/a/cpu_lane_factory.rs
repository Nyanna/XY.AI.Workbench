use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

/// Creates plain host lanes without a stream.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CpuLaneFactory;
