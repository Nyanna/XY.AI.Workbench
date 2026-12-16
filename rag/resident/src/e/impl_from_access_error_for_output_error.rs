use crate::d::output_error::OutputError::Memory;
use crate::a::access_error::AccessError;
use crate::d::output_error::OutputError;
use std::convert::From;

impl From<AccessError> for OutputError {
    fn from(e: AccessError) -> Self {
        Memory(e)
    }
}
