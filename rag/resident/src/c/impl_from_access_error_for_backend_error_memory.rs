use crate::b::backend_error_memory::BackendErrorMemory::Access;
use crate::a::access_error::AccessError;
use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::From;

impl From<AccessError> for BackendErrorMemory {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
