use crate::b::format_error::FormatError;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::mismatch::Mismatch;
use crate::b::format_error::FormatError::SchemaIncompatible;
use std::string::ToString;

pub(crate) fn dimension_error(dimension: usize) -> FormatError {
    SchemaIncompatible {
        mismatches: vec![
            Mismatch::new(KEY_DIMENSION, EXPECTED_VECTOR_DIMENSION, & dimension
            .to_string(),)
        ],
    }
}

pub(crate) const EXPECTED_VECTOR_DIMENSION: &str = "1..=2147483647";
