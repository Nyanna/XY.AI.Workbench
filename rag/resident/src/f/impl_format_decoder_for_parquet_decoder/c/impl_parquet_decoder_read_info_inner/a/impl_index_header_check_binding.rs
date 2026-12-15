use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_compute_dtype::KEY_COMPUTE_DTYPE;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
use crate::a::mismatch::Mismatch;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::b::format_error::FormatError::SchemaIncompatible;

impl IndexHeader {
    pub(crate) fn check_binding(&self, expected: &IndexHeader) -> Result<(), FormatError> {
        let mismatches: Vec<Mismatch> = self
            .to_kv()
            .into_iter()
            .zip(expected.to_kv())
            .filter(|((key, _), _)| key != KEY_MAX_STAMP && key != KEY_COMPUTE_DTYPE)
            .filter(|((_, found), (_, wanted))| found != wanted)
            .map(|((key, found), (_, wanted))| Mismatch {
                key,
                expected: wanted,
                found,
            })
            .collect();
        if mismatches.is_empty() {
            Ok(())
        } else {
            Err(SchemaIncompatible {
                mismatches,
            })
        }
    }
}
