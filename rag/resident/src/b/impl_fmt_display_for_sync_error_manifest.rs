use crate::a::sync_error_manifest::SyncErrorManifest;
use std::fmt;

impl fmt::Display for SyncErrorManifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sync failed: {}", self.cause)
    }
}
