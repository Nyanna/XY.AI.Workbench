use crate::a::pool_norm_error::PoolNormError;
use std::fmt;

impl fmt::Display for PoolNormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PoolNormError::UnsupportedPooling(s) => {
                write!(f, "nicht unterstütztes Pooling: {s}")
            }
            PoolNormError::ShapeMismatch(s) => write!(f, "ungültige Form: {s}"),
            PoolNormError::ZeroDimension => {
                write!(f, "dimension muss größer als 0 sein")
            }
        }
    }
}
