use crate::b::addon_error::AddonError::Cancelled;
use crate::b::addon_error::AddonError::Enqueue;
use crate::b::addon_error::AddonError::NoQueryVectors;
use crate::b::addon_error::AddonError::TaskFailed;
use crate::b::addon_error::AddonError::UnexpectedOutput;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use crate::a::stage_addons::StageAddons;
use std::fmt;

impl Display for AddonError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Enqueue(e) => write!(f, "{e}"),
            Cancelled { stage } => {
                write!(f, "task cancelled at stage {stage:?}")
            }
            TaskFailed { stage, message } => {
                write!(f, "task failed at stage {stage:?}: {message}")
            }
            UnexpectedOutput { stage } => {
                write!(f, "unexpected task output at stage {stage:?}")
            }
            NoQueryVectors => {
                write!(f, "embedding returned no query vectors")
            }
        }
    }
}
