use crate::a::entry_id::EntryId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;

impl ResidentTask {
    /// Checks the invariants the engine cannot report once the task is submitted.
    pub(crate) fn validate(&self) -> Result<(), ResidentTaskError> {
        match self {
            Embed { texts, target: Some(target), .. }
                if target.entries.len() != texts.len() =>
            {
                Err(
                    Contract(
                        format!(
                            "index write has {} entries for {} texts",
                            target.entries.len(),
                            texts.len()
                        ),
                    ),
                )
            }
            Search { query, .. } if query.is_empty() => {
                Err(Contract("search query vector is empty".into()))
            }
            _ => Ok(()),
        }
    }
}
