use crate::c::combination_error::CombinationError;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::c::combination_error::CombinationError::InvalidName;

/// Axis and value names must survive the text form.
pub(crate) fn check_name(name: &str) -> Result<(), CombinationError> {
    let bad = name.is_empty()
        || name.contains(',')
        || name.contains('=')
        || name.trim() != name;
    if bad {
        return Err(InvalidName(name.to_string()));
    }
    Ok(())
}
