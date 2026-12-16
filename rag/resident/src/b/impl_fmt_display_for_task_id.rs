use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::task_id::TaskId;
use std::fmt;

impl Display for TaskId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(&self.0, f)
    }
}
