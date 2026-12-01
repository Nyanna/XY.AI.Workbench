use crate::a::progress_counter::ProgressCounter;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) enum BatchMode {
    Normal,
    Persistent { counter: Arc<dyn ProgressCounter> },
}
