use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Condvar;
use std::sync::Mutex;

/// Outcome slot shared by the initializer and the callers waiting on its attempt.
pub(crate) struct AttemptManager {
    pub(crate) result: Mutex<Option<Result<(), String>>>,
    pub(crate) done: Condvar,
}
