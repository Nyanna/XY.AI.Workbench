use crate::a::encoder_error::EncoderError;
use std::fmt;

impl fmt::Display for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncoderError::Incompatible { what, expected, actual } => {
                write!(
                    f, "inkompatibel: {what}: erwartet {expected}, tatsächlich {actual}"
                )
            }
            EncoderError::Device(s) => write!(f, "Device-Error: {s}"),
            EncoderError::Memory(s) => write!(f, "Memory-Error: {s}"),
            EncoderError::Processing(s) => write!(f, "Verarbeitungsfehler: {s}"),
        }
    }
}
