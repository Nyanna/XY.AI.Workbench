use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DTypeD {
    F32,
    F16,
    BF16,
    U8,
    U32,
    I64,
}
