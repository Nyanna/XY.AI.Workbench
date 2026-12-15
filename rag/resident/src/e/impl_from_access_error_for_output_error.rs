use crate::a::access_error::AccessError;
use crate::d::output_error::OutputError;
use std::convert::From;
use crate::d::output_error::OutputError::Memory;

impl From<AccessError> for OutputError {
    fn from(e: AccessError) -> Self {
        Memory(e)
    }
}
