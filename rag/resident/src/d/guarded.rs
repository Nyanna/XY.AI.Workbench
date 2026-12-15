use crate::c::decode_error::DecodeError;
use std::convert::Into;
use std::ops::FnOnce;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;
use crate::c::decode_error::DecodeError::Footer;

pub(crate) fn guarded<T>(f: impl FnOnce() -> Result<T, DecodeError>) -> Result<T, DecodeError> {
    catch_unwind(AssertUnwindSafe(f))
        .unwrap_or_else(|_| Err(Footer("malformed file".into())))
}
