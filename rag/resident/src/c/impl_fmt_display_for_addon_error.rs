use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use crate::a::stage_addons::StageAddons;
use std::fmt;

impl fmt::Display for AddonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddonError::Enqueue(e) => write!(f, "{e}"),
            AddonError::Cancelled { stage } => {
                write!(f, "task cancelled at stage {stage:?}")
            }
            AddonError::TaskFailed { stage, message } => {
                write!(f, "task failed at stage {stage:?}: {message}")
            }
            AddonError::UnexpectedOutput { stage } => {
                write!(f, "unexpected task output at stage {stage:?}")
            }
            AddonError::NoQueryVectors => {
                write!(f, "embedding returned no query vectors")
            }
        }
    }
}
