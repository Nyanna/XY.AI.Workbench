use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

/// CPU reference implementation (default and fallback).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CpuBatchCompute;
