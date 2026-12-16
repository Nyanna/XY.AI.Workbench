use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::adapter_error::AdapterError::Overflow;
use std::result::Result;

pub(crate) fn elems_to_bytes(dtype: DTypeD, elems: u64) -> Result<u64, AdapterError> {
    elems.checked_mul(dtype.size_in_bytes() as u64).ok_or(Overflow)
}

#[cfg(test)]
#[path = "test/elems_to_bytes.rs"]
mod tests;
