use crate::c::combination::Combination;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

pub(crate) fn no_precision(_: &Combination) -> Result<(), String> {
    Ok(())
}
