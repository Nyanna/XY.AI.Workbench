use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::c::combination_error::CombinationError::DuplicateAxis;
use crate::c::combination_error::CombinationError::Parse;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::str::FromStr;

impl FromStr for Combination {
    type Err = CombinationError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut combo = Combination::new();
        if text.trim().is_empty() {
            return Ok(combo);
        }
        for pair in text.split(',') {
            let pair = pair.trim();
            let Some((axis, value)) = pair.split_once('=') else {
                return Err(Parse(format!("pair {pair:?} has no '='")));
            };
            if axis.is_empty() || value.is_empty() {
                return Err(Parse(format!("pair {pair:?} has an empty part")));
            }
            let axis = AxisCapability::new(axis);
            if combo.value(&axis).is_some() {
                return Err(DuplicateAxis(axis));
            }
            combo.set(axis, ValueCapability::new(value))?;
        }
        Ok(combo)
    }
}
