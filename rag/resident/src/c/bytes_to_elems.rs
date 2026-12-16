use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::adapter_error::AdapterError::NotElementMultiple;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn bytes_to_elems(dtype: DTypeD, bytes: u64) -> Result<u64, AdapterError> {
    let elem_size = dtype.size_in_bytes();
    if bytes % elem_size as u64 != 0 {
        return Err(NotElementMultiple {
            bytes,
            elem_size,
        });
    }
    Ok(bytes / elem_size as u64)
}
