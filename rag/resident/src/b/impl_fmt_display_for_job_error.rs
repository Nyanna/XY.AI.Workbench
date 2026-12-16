use crate::a::job_error::JobError::Panicked;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::job_error::JobError;
use std::fmt;

impl Display for JobError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Panicked(msg) => write!(f, "job panicked: {msg}"),
        }
    }
}
