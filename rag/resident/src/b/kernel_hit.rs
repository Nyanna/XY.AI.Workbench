use crate::a::addr::Addr;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

/// The only per-hit kernel result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct KernelHit {
    pub(crate) addr: Addr,
    pub(crate) score: f32,
}
