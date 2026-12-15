use crate::a::pool_norm_error::PoolNormError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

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
