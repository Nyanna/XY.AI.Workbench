use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::a::d_type_d::DTypeD;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::operands::operands as operands_operands;
use crate::c::scoring_fn::scoring as scoring_fn_scoring;
use std::cmp::PartialEq;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

/// Document dtype from `scoring`, else from `operands`; fp32 when neither is present.
pub(crate) fn gpu_dtype(combo: &Combination) -> Result<DTypeD, String> {
    let check = |axis: &AxisCapability| -> Result<Option<DTypeD>, String> {
        match combo.value(axis) {
            None => Ok(None),
            Some(value) => {
                dtype_of(value)
                    .map(Some)
                    .ok_or_else(|| {
                        format!(
                            "axis {axis}: value {value} is not supported by the gpu scorer (fp32, fp16)"
                        )
                    })
            }
        }
    };
    let scoring = scoring_fn_scoring();
    let operands = operands_operands();
    let by_scoring = check(&scoring)?;
    let by_operands = check(&operands)?;
    match (by_scoring, by_operands) {
        (Some(a), Some(b)) if a != b => {
            Err(
                format!(
                    "axes {scoring} and {operands} disagree: {} vs {}", combo.value(&
                    scoring).map_or(String::new(), | v | v.to_string()), combo.value(&
                    operands).map_or(String::new(), | v | v.to_string()),
                ),
            )
        }
        (Some(a), _) | (None, Some(a)) => Ok(a),
        (None, None) => Ok(DTypeD::F32),
    }
}

pub(crate) fn dtype_of(value: &ValueCapability) -> Option<DTypeD> {
    if *value == fp32() {
        Some(DTypeD::F32)
    } else if *value == fp16() {
        Some(DTypeD::F16)
    } else {
        None
    }
}
