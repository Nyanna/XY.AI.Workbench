use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::sync_error_manifest::SyncErrorManifest;
use std::fmt;

impl Display for SyncErrorManifest {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "sync failed: {}", self.cause)
    }
}
