use crate::a::pool_norm_error::PoolNormError::ShapeMismatch;
use crate::a::pool_norm_error::PoolNormError::UnsupportedPooling;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::pool_norm_error::PoolNormError;
use std::fmt;

impl Display for PoolNormError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnsupportedPooling(s) => {
                write!(f, "nicht unterstütztes Pooling: {s}")
            }
            ShapeMismatch(s) => write!(f, "ungültige Form: {s}"),
            ZeroDimension => {
                write!(f, "dimension muss größer als 0 sein")
            }
        }
    }
}
