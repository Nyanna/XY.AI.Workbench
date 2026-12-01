use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct CpuFeatures {
    pub(crate) avx2: bool,
    pub(crate) f16c: bool,
    pub(crate) fma: bool,
    pub(crate) vnni: bool,
}
