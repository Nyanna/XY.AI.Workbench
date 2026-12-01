use crate::b::batch_info::BatchInfo;
use crate::g::task_spec::TaskSpec;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

/// Builds the payload as the chain wiring contract describes.
pub(crate) struct ChainBuilder {
    pub(crate) batch: Option<BatchInfo>,
    pub(crate) seen: Mutex<Vec<TaskSpec>>,
}
