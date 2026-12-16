use crate::a::access_error::AccessError;
use crate::a::host_buffer::HostBuffer;
use crate::a::access_error::AccessError::OutOfBounds;
use std::ops::Range;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl HostBuffer {
    pub(crate) fn range(
        &self,
        offset: usize,
        len: usize,
    ) -> Result<Range<usize>, AccessError> {
        match offset.checked_add(len) {
            Some(end) if end <= self.len => Ok(offset..end),
            _ => {
                Err(OutOfBounds {
                    offset,
                    len,
                    region_len: self.len,
                })
            }
        }
    }
}
