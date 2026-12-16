use crate::a::entry_projection::EntryProjection;
use crate::c::build_projection::a::kind::Kind;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use crate::a::projection_error::ProjectionError::IncompatibleShape;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn check_entry(
    entry: &EntryProjection<'_>,
    name: &str,
    expected: &[usize],
) -> Result<Kind, ProjectionError> {
    if entry.shape != expected {
        return Err(IncompatibleShape {
            tensor: name.to_owned(),
            actual: entry.shape.clone(),
            expected: expected.to_vec(),
        });
    }
    Kind::parse(entry.dtype)
        .ok_or_else(|| IncompatibleDType {
            tensor: name.to_owned(),
            dtype: entry.dtype.to_owned(),
        })
}
