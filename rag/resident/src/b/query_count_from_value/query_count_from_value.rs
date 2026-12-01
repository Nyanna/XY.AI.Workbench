use crate::a::batch_error_bench::BatchErrorBench;
use crate::b::query_count_from_value::a::default_queries::DEFAULT_QUERIES;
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

pub(crate) fn query_count_from_value(value: Option<&str>, max_queries: usize) -> Result<usize, BatchErrorBench> {
    let Some(text) = value else {
        return Ok(DEFAULT_QUERIES.min(max_queries));
    };
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(BatchErrorBench::NotNumeric { value: text.to_string() });
    }
    let too_large = || BatchErrorBench::TooLarge { value: text.to_string(), max: max_queries };
    let parsed: u64 = text.parse().map_err(|_| too_large())?;
    if parsed == 0 {
        return Err(BatchErrorBench::Zero);
    }
    match usize::try_from(parsed) {
        Ok(n) if n <= max_queries => Ok(n),
        _ => Err(too_large()),
    }
}

#[cfg(test)]
#[path = "test/query_count_from_value.rs"]
mod tests;
