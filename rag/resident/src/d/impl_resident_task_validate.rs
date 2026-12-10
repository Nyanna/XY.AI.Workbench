use crate::a::entry_id::EntryId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ResidentTask {
    /// Checks the invariants the engine cannot report once the task is submitted.
    pub(crate) fn validate(&self) -> Result<(), ResidentTaskError> {
        match self {
            ResidentTask::Embed { texts, target: Some(target), .. }
                if target.entries.len() != texts.len() =>
            {
                Err(
                    ResidentTaskError::Contract(
                        format!(
                            "index write has {} entries for {} texts",
                            target.entries.len(),
                            texts.len()
                        ),
                    ),
                )
            }
            ResidentTask::Search { query, .. } if query.is_empty() => {
                Err(ResidentTaskError::Contract("search query vector is empty".into()))
            }
            _ => Ok(()),
        }
    }
}
