use crate::a::enqueue_error::EnqueueError;
use crate::a::stage_addons::StageAddons;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AddonError {
    Enqueue(EnqueueError),
    Cancelled { stage: StageAddons },
    /// Task completed with `Err(Failed(e))`; `message` is `format!("{:?}", e)`.
    TaskFailed { stage: StageAddons, message: String },
    /// Result did not have the expected kind.
    UnexpectedOutput { stage: StageAddons },
    /// Embedding returned no vector.
    NoQueryVectors,
}

#[cfg(test)]
#[path = "test/addon_error.rs"]
mod tests;
