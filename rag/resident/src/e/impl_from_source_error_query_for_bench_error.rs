use crate::d::bench_error::BenchError;
use crate::b::source_error_query::SourceErrorQuery;
use std::convert::From;
use crate::d::bench_error::BenchError::Source;

impl From<SourceErrorQuery> for BenchError {
    fn from(e: SourceErrorQuery) -> Self {
        Source(e)
    }
}
