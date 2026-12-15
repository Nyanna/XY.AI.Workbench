use crate::a::access_error::AccessError;
use crate::a::adapter_error::AdapterError;
use crate::b::backend_error_memory::BackendErrorMemory;
use std::clone::Clone;
use std::convert::From;
use crate::a::access_error::AccessError::OutOfBounds;
use crate::a::adapter_error::AdapterError::Overflow;

#[test]
fn wrapped_errors_convert() {
    let access = OutOfBounds {
        offset: 1,
        len: 2,
        region_len: 2,
    };
    assert_eq!(BackendErrorMemory::from(access.clone()), BackendErrorMemory::Access(access));
    let adapter = Overflow;
    assert_eq!(BackendErrorMemory::from(adapter.clone()), BackendErrorMemory::Adapter(adapter));
}
