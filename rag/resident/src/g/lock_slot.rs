use crate::f::step_output::StepOutput;
use std::option::Option;
use std::sync::Mutex;
use std::sync::MutexGuard;

pub(crate) fn lock_slot(slot: &Mutex<Option<StepOutput>>) -> MutexGuard<'_, Option<StepOutput>> {
    slot.lock().unwrap_or_else(|p| p.into_inner())
}
