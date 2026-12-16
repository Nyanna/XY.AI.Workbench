use crate::a::access_error::AccessError::OutOfBounds;
use crate::a::access_error::AccessError;

pub(crate) fn out_of_bounds(offset: usize, len: usize, region_len: usize) -> AccessError {
    OutOfBounds {
        offset,
        len,
        region_len,
    }
}
