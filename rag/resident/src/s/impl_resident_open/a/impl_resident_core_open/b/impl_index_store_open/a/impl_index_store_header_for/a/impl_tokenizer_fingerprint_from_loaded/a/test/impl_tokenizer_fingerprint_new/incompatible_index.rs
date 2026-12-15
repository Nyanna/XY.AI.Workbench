use crate::b::format_error::FormatError;
use crate::a::mismatch::Mismatch;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;
use crate::b::format_error::FormatError::SchemaIncompatible;
use std::fmt::Debug;

pub(crate) fn incompatibleIndex(r: Result<impl Debug, FormatError>) -> Vec<Mismatch> {
    match r {
        Err(SchemaIncompatible { mismatches }) => {
            assert!(! mismatches.is_empty());
            mismatches
        }
        other => panic!("expected SchemaIncompatible, got {other:?}"),
    }
}
