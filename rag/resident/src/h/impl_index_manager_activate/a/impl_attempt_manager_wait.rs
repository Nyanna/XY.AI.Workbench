use crate::a::attempt_manager::AttemptManager;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;

impl AttemptManager {
    pub(crate) fn wait(&self) -> Result<(), String> {
        let mut slot = self.result.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(outcome) = slot.as_ref() {
                return outcome.clone();
            }
            slot = self.done.wait(slot).unwrap_or_else(|e| e.into_inner());
        }
    }
}
