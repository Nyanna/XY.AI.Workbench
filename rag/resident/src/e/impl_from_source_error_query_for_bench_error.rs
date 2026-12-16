use crate::d::bench_error::BenchError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::d::bench_error::BenchError::Source;
use std::convert::From;

impl From<SourceErrorQuery> for BenchError {
    fn from(e: SourceErrorQuery) -> Self {
        Source(e)
    }
}
