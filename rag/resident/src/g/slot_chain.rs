use crate::f::step_output::StepOutput;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) type SlotChain = Arc<Mutex<Option<StepOutput>>>;
