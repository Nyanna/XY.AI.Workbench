use crate::a::access_method::AccessMethod;
use crate::b::index_error::IndexError;
use std::fmt;

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexError::InvalidVectorLength { len, elem_size } => {
                write!(
                    f,
                    "vector length {len} is not a multiple of element size {elem_size}"
                )
            }
            IndexError::Unsupported(method) => {
                write!(f, "access method {method:?} is not supported by this index")
            }
            IndexError::NotFound => write!(f, "unknown node or cell"),
            IndexError::Backend(msg) => write!(f, "index backend error: {msg}"),
        }
    }
}
