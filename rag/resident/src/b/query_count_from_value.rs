use crate::a::batch_error_bench::BatchErrorBench;
use std::cmp::Ord;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::batch_error_bench::BatchErrorBench::NotNumeric;
use crate::a::batch_error_bench::BatchErrorBench::TooLarge;
use crate::a::batch_error_bench::BatchErrorBench::Zero;

pub(crate) fn query_count_from_value(value: Option<&str>, max_queries: usize) -> Result<usize, BatchErrorBench> {
    let Some(text) = value else {
        return Ok(DEFAULT_QUERIES.min(max_queries));
    };
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(NotNumeric { value: text.to_string() });
    }
    let too_large = || TooLarge { value: text.to_string(), max: max_queries };
    let parsed: u64 = text.parse().map_err(|_| too_large())?;
    if parsed == 0 {
        return Err(Zero);
    }
    match usize::try_from(parsed) {
        Ok(n) if n <= max_queries => Ok(n),
        _ => Err(too_large()),
    }
}

pub(crate) const DEFAULT_QUERIES: usize = 8;

#[cfg(test)]
#[path = "test/query_count_from_value.rs"]
mod tests;
