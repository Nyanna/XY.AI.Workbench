use crate::a::launch_outcome::LaunchOutcome;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use crate::a::launch_outcome::LaunchOutcome::Partial;

pub(crate) fn partial() -> Result<LaunchOutcome, String> {
    Ok(Partial {
        queries_done: 1,
        hits: 0,
    })
}
