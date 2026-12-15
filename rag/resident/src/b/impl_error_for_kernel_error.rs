use crate::a::kernel_error::KernelError;
use std::error::Error;

impl Error for KernelError {}
