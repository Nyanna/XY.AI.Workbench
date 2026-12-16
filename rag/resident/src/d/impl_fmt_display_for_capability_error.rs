use crate::c::capability_error::CapabilityError;
use crate::a::name::Name;
use std::fmt;

impl fmt::Display for CapabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CapabilityError::EmptyValueSet { axis } => {
                write!(f, "axis '{}' has an empty value set", axis)
            }
        }
    }
}
