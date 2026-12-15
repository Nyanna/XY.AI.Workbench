use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::region_backend::RegionBackend;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::access_error::AccessError::OutOfBounds;

impl AccessRegion {
    /// `Ok(true)` if the backend must be called, `Ok(false)` for an empty in-bounds access.
    pub(crate) fn check_range(&self, offset: usize, len: usize) -> Result<bool, AccessError> {
        let region_len = self.backend.len();
        match offset.checked_add(len) {
            Some(end) if end <= region_len => Ok(len != 0),
            _ => {
                Err(OutOfBounds {
                    offset,
                    len,
                    region_len,
                })
            }
        }
    }
}
