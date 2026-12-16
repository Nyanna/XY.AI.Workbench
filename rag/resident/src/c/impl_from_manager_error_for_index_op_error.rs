use crate::a::index_op_error::IndexOpError;
use crate::b::manager_error::ManagerError;
use crate::a::index_op_error::IndexOpError::Transfer;
use std::convert::From;
use std::string::ToString;

impl From<ManagerError> for IndexOpError {
    fn from(e: ManagerError) -> Self {
        Transfer(e.to_string())
    }
}
