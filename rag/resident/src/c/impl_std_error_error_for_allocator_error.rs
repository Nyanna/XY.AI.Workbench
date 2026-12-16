use std::error::Error;
use crate::b::allocator_error::AllocatorError;

impl Error for AllocatorError {}
