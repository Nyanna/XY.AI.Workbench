use crate::c::decode_error::DecodeError::Data;
use std::fmt::Debug;
use crate::c::decode_error::DecodeError;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn assert_data<T: Debug>(r: Result<T, DecodeError>) {
    match r {
        Err(Data(_)) => {}
        other => panic!("expected data error, got {other:?}"),
    }
}
