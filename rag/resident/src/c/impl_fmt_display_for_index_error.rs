use crate::a::access_method::AccessMethod;
use crate::b::index_error::IndexError;
use std::fmt;
use crate::b::index_error::IndexError::Backend;
use crate::b::index_error::IndexError::InvalidVectorLength;
use crate::b::index_error::IndexError::NotFound;
use crate::b::index_error::IndexError::Unsupported;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for IndexError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidVectorLength { len, elem_size } => {
                write!(
                    f,
                    "vector length {len} is not a multiple of element size {elem_size}"
                )
            }
            Unsupported(method) => {
                write!(f, "access method {method:?} is not supported by this index")
            }
            NotFound => write!(f, "unknown node or cell"),
            Backend(msg) => write!(f, "index backend error: {msg}"),
        }
    }
}
