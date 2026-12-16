use crate::a::adapter_error::AdapterError;
use crate::b::layout_layout::LayoutLayout;
use crate::a::adapter_error::AdapterError::Overflow;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn checked_elem_count(layout: &LayoutLayout) -> Result<u64, AdapterError> {
    if layout.shape().contains(&0) {
        return Ok(0);
    }
    layout
        .shape()
        .iter()
        .try_fold(1u64, |acc, &d| acc.checked_mul(d as u64))
        .ok_or(Overflow)
}
