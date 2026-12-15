use crate::a::index_op_error::IndexOpError;
use crate::b::manager_error::ManagerError;
use std::convert::From;
use std::string::ToString;
use crate::a::index_op_error::IndexOpError::Transfer;

impl From<ManagerError> for IndexOpError {
    fn from(e: ManagerError) -> Self {
        Transfer(e.to_string())
    }
}
