use crate::a::encoder_error::EncoderError;
use std::fmt;
use crate::a::encoder_error::EncoderError::Device;
use crate::a::encoder_error::EncoderError::Incompatible;
use crate::a::encoder_error::EncoderError::Memory;
use crate::a::encoder_error::EncoderError::Processing;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EncoderError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Incompatible { what, expected, actual } => {
                write!(
                    f, "inkompatibel: {what}: erwartet {expected}, tatsächlich {actual}"
                )
            }
            Device(s) => write!(f, "Device-Error: {s}"),
            Memory(s) => write!(f, "Memory-Error: {s}"),
            Processing(s) => write!(f, "Verarbeitungsfehler: {s}"),
        }
    }
}
