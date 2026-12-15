use crate::a::projection_error::ProjectionError;
use std::fmt;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use crate::a::projection_error::ProjectionError::IncompatibleShape;
use crate::a::projection_error::ProjectionError::InputDimMismatch;
use crate::a::projection_error::ProjectionError::Load;
use crate::a::projection_error::ProjectionError::WeightNameMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ProjectionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
            IncompatibleShape { tensor, actual, expected } => {
                write!(
                    f,
                    "inkompatibel: Tensor {tensor} hat Shape {actual:?}, erwartet {expected:?}"
                )
            }
            IncompatibleDType { tensor, dtype } => {
                write!(
                    f,
                    "inkompatibel: Tensor {tensor} hat nicht unterstützten Typ {dtype}"
                )
            }
            Load { path: Some(path), reason } => {
                write!(f, "Load-Error: {reason} ({})", path.display())
            }
            Load { path: None, reason } => {
                write!(f, "Load-Error: {reason}")
            }
            InputDimMismatch { expected, actual } => {
                write!(f, "Eingabedimension {actual} statt {expected}")
            }
        }
    }
}
