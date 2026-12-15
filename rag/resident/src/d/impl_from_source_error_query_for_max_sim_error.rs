use crate::c::max_sim_error::MaxSimError;
use crate::b::source_error_query::SourceErrorQuery;
use std::convert::From;
use crate::c::max_sim_error::MaxSimError::Source;

impl From<SourceErrorQuery> for MaxSimError {
    fn from(e: SourceErrorQuery) -> Self {
        Source(e)
    }
}
