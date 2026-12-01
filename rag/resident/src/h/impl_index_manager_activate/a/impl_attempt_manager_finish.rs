use crate::a::attempt_manager::AttemptManager;
use std::mem::drop;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;

impl AttemptManager {
    pub(crate) fn finish(&self, outcome: Result<(), String>) {
        let mut slot = self.result.lock().unwrap_or_else(|e| e.into_inner());
        *slot = Some(outcome);
        drop(slot);
        self.done.notify_all();
    }
}
