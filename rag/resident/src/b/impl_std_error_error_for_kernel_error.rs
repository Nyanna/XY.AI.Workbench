use std::error::Error;
use crate::a::kernel_error::KernelError;

impl Error for KernelError {}
