use crate::a::access_error::AccessError;
use std::fmt;

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessError::OutOfBounds { offset, len, region_len } => {
                write!(
                    f,
                    "Zugriff außerhalb der Region: offset={offset} len={len} region_len={region_len}"
                )
            }
            AccessError::Backend(text) => {
                write!(f, "Speicherzugriff fehlgeschlagen: {text}")
            }
        }
    }
}
