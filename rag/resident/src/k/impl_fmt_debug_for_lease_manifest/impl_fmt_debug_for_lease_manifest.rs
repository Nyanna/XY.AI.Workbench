use crate::j::lease_manifest::LeaseManifest;
use std::fmt;

impl fmt::Debug for LeaseManifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lease").field("generation", &self.generation()).finish()
    }
}
