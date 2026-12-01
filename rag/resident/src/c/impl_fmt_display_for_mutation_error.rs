use crate::a::access_error::AccessError;
use crate::a::kernel_mode::KernelMode;
use crate::b::mutation_error::MutationError;
use std::fmt;

impl fmt::Display for MutationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MutationError::NoGap => write!(f, "no open gap"),
            MutationError::NullPointer => write!(f, "null pointer is not a valid target"),
            MutationError::Misaligned { value } => {
                write!(f, "pointer value {value:#x} is not 8-byte aligned")
            }
            MutationError::ModeViolation { mode } => {
                write!(f, "operation not allowed in kernel mode {mode:?}")
            }
            MutationError::Access(e) => write!(f, "region access failed: {e}"),
        }
    }
}
