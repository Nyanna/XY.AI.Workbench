use crate::c::decode_error::DecodeError;
use crate::f::impl_format_decoder_for_parquet_decoder::a::checked_add::checked_add;
use std::iter::Iterator;
use std::result::Result;

pub(crate) fn total_rows(counts: &[u64]) -> Result<u64, DecodeError> {
    counts.iter().try_fold(0u64, |sum, &n| checked_add(sum, n))
}
