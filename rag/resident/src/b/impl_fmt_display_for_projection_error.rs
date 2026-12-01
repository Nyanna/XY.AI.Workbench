use crate::a::projection_error::ProjectionError;
use std::fmt;
use std::option::Option::None;
use std::option::Option::Some;

impl fmt::Display for ProjectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectionError::WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
            ProjectionError::IncompatibleShape { tensor, actual, expected } => {
                write!(
                    f,
                    "inkompatibel: Tensor {tensor} hat Shape {actual:?}, erwartet {expected:?}"
                )
            }
            ProjectionError::IncompatibleDType { tensor, dtype } => {
                write!(
                    f,
                    "inkompatibel: Tensor {tensor} hat nicht unterstützten Typ {dtype}"
                )
            }
            ProjectionError::Load { path: Some(path), reason } => {
                write!(f, "Load-Error: {reason} ({})", path.display())
            }
            ProjectionError::Load { path: None, reason } => {
                write!(f, "Load-Error: {reason}")
            }
            ProjectionError::InputDimMismatch { expected, actual } => {
                write!(f, "Eingabedimension {actual} statt {expected}")
            }
        }
    }
}
