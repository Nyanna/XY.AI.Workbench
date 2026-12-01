use crate::a::batch_error_bench::BatchErrorBench;
use crate::c::combination::Combination;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::b::query_count_from_value::query_count_from_value::query_count_from_value;
use std::iter::Iterator;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

/// Checks shared by both measurers; the first failure decides. Returns the query count and the
/// result of the measurer-specific precision check.
pub(crate) fn preflight<T>(
    combo: &Combination,
    max_queries: usize,
    precision: impl FnOnce(&Combination) -> Result<T, String>,
) -> Result<(usize, T), String> {
    if let Some(i) = combo.seq_lens.iter().position(|len| *len == 0) {
        return Err(format!("sequence length at position {i} is zero"));
    }
    let batch = combo.value(&crate::c::batch_size_capability::batch_sizeCapability()).map(|v| v.as_str());
    let n = query_count_from_value(batch, max_queries).map_err(|e| e.to_string())?;
    let checked = precision(combo)?;
    Ok((n, checked))
}
