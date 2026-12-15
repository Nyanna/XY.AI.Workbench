use crate::a::kernel_error::KernelError;
use std::fmt;
use crate::a::kernel_error::KernelError::CompileError;
use crate::a::kernel_error::KernelError::MissingFunction;
use crate::a::kernel_error::KernelError::ModuleLoadError;
use crate::a::kernel_error::KernelError::Unavailable;
use crate::a::kernel_error::KernelError::UnknownKernel;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for KernelError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Unavailable(t) => write!(f, "kernel unavailable: {t}"),
            UnknownKernel(n) => write!(f, "unknown kernel: {n}"),
            CompileError { log } => {
                write!(f, "kernel compilation failed: {log}")
            }
            ModuleLoadError(t) => {
                write!(f, "kernel module load failed: {t}")
            }
            MissingFunction { kernel, symbol } => {
                write!(f, "kernel {kernel}: symbol {symbol} missing in module")
            }
        }
    }
}
