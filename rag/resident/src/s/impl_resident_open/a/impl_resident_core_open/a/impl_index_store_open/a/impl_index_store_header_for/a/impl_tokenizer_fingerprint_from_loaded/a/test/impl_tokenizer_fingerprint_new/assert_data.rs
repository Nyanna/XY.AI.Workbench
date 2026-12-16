use crate::c::decode_error::DecodeError;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn assert_data<T: std::fmt::Debug>(r: Result<T, DecodeError>) {
    match r {
        Err(DecodeError::Data(_)) => {}
        other => panic!("expected data error, got {other:?}"),
    }
}
