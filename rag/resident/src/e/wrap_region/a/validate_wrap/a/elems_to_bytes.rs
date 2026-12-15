use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use std::result::Result;
use crate::a::adapter_error::AdapterError::Overflow;

pub(crate) fn elems_to_bytes(dtype: DTypeD, elems: u64) -> Result<u64, AdapterError> {
    elems.checked_mul(dtype.size_in_bytes() as u64).ok_or(Overflow)
}

#[cfg(test)]
#[path = "test/elems_to_bytes.rs"]
mod tests;
