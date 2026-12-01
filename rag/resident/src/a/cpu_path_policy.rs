use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

/// The only compute path of the CPU: f32 on the query lane.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CpuPathPolicy;
