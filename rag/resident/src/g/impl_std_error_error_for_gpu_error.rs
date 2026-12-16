use std::error::Error;
use crate::f::gpu_error::GpuError;

impl Error for GpuError {}
