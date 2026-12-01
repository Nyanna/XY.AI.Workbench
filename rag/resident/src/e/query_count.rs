use crate::a::batch_error_bench::BatchErrorBench;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::b::query_count_from_value::query_count_from_value::query_count_from_value;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn query_count(combo: &CapabilitySet, max_queries: usize) -> Result<usize, BatchErrorBench> {
    match combo.values(&crate::c::batch_size_capability::batch_sizeCapability()) {
        None => query_count_from_value(None, max_queries),
        Some(values) => match values.len() {
            0 => query_count_from_value(None, max_queries),
            1 => {
                let value = values.iter().next().map(|v| v.as_str());
                query_count_from_value(value, max_queries)
            }
            count => Err(BatchErrorBench::Ambiguous { count }),
        },
    }
}

#[cfg(test)]
#[path = "test/query_count.rs"]
mod tests;
