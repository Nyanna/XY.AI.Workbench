use crate::c::max_sim_error::MaxSimError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::max_sim_error::MaxSimError::Source;
use std::convert::From;

impl From<SourceErrorQuery> for MaxSimError {
    fn from(e: SourceErrorQuery) -> Self {
        Source(e)
    }
}
