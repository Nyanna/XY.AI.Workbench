use crate::a::access_error::AccessError;
use crate::a::kernel_mode::KernelMode;
use crate::b::mutation_error::MutationError;
use std::fmt;
use crate::b::mutation_error::MutationError::Access;
use crate::b::mutation_error::MutationError::Misaligned;
use crate::b::mutation_error::MutationError::ModeViolation;
use crate::b::mutation_error::MutationError::NoGap;
use crate::b::mutation_error::MutationError::NullPointer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for MutationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoGap => write!(f, "no open gap"),
            NullPointer => write!(f, "null pointer is not a valid target"),
            Misaligned { value } => {
                write!(f, "pointer value {value:#x} is not 8-byte aligned")
            }
            ModeViolation { mode } => {
                write!(f, "operation not allowed in kernel mode {mode:?}")
            }
            Access(e) => write!(f, "region access failed: {e}"),
        }
    }
}
