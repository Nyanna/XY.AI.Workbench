use crate::a::kernel_error::KernelError;
use std::fmt;

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::Unavailable(t) => write!(f, "kernel unavailable: {t}"),
            KernelError::UnknownKernel(n) => write!(f, "unknown kernel: {n}"),
            KernelError::CompileError { log } => {
                write!(f, "kernel compilation failed: {log}")
            }
            KernelError::ModuleLoadError(t) => {
                write!(f, "kernel module load failed: {t}")
            }
            KernelError::MissingFunction { kernel, symbol } => {
                write!(f, "kernel {kernel}: symbol {symbol} missing in module")
            }
        }
    }
}
