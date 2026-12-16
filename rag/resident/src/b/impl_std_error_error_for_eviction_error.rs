use std::error::Error;
use crate::a::eviction_error::EvictionError;

impl Error for EvictionError {}
