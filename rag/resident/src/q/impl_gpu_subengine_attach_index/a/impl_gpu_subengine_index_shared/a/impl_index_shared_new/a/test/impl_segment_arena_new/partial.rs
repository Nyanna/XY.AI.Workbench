use crate::a::launch_outcome::LaunchOutcome;
use crate::a::launch_outcome::LaunchOutcome::Partial;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

pub(crate) fn partial() -> Result<LaunchOutcome, String> {
    Ok(Partial {
        queries_done: 1,
        hits: 0,
    })
}
