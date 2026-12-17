use crate::a::axis::AXIS;
use crate::c::combination::Combination;
use crate::a::d_type_d::DTypeD;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::a::d_type_d::DTypeD::F16;
use crate::a::d_type_d::DTypeD::F32;
use crate::e::measure_error::MeasureError::Config;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn encoder_dtype(combo: &Combination) -> Result<DTypeD, MeasureError> {
    match combo
        .values()
        .iter()
        .find(|(axis, _)| axis.as_str() == AXIS)
        .map(|(_, value)| value.as_str())
    {
        Some("f32") => Ok(F32),
        Some("f16") => Ok(F16),
        _ => Err(Config("unknown encoder compute dtype".into())),
    }
}
