use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError;
use std::convert::Into;
use std::result::Result;

pub(crate) fn checked_add(a: u64, b: u64) -> Result<u64, DecodeError> {
    a.checked_add(b)
        .ok_or_else(|| Data("row count overflow".into()))
}
