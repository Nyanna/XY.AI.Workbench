use std::error::Error;
use crate::b::backend_error_memory::BackendErrorMemory;

impl Error for BackendErrorMemory {}
