use crate::c::capability_error::CapabilityError;
use crate::a::name::Name;
use std::fmt;
use crate::c::capability_error::CapabilityError::EmptyValueSet;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for CapabilityError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            EmptyValueSet { axis } => {
                write!(f, "axis '{}' has an empty value set", axis)
            }
        }
    }
}
