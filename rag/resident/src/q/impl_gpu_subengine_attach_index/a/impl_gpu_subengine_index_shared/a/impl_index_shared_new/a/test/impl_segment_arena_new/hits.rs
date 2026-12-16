use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::a::launch_outcome::LaunchOutcome;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

pub(crate) fn hits(n: u64) -> Result<LaunchOutcome, String> {
    Ok(Hits { hits: n })
}
