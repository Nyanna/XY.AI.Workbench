use crate::a::access_error::AccessError;
use crate::a::kernel_mode::KernelMode;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MutationError {
    /// Reserved; never produced.
    NoGap,
    /// The new pointer is 0.
    NullPointer,
    /// The new value is not 8-byte aligned.
    Misaligned { value: u64 },
    /// Reserved; never produced.
    ModeViolation { mode: KernelMode },
    Access(AccessError),
}

#[cfg(test)]
#[path = "test/mutation_error.rs"]
mod tests;
