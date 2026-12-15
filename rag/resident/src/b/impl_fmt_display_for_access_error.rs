use crate::a::access_error::AccessError;
use std::fmt;
use crate::a::access_error::AccessError::Backend;
use crate::a::access_error::AccessError::OutOfBounds;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for AccessError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            OutOfBounds { offset, len, region_len } => {
                write!(
                    f,
                    "Zugriff außerhalb der Region: offset={offset} len={len} region_len={region_len}"
                )
            }
            Backend(text) => {
                write!(f, "Speicherzugriff fehlgeschlagen: {text}")
            }
        }
    }
}
