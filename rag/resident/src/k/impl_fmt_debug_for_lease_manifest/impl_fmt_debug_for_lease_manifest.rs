use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::j::lease_manifest::LeaseManifest;
use std::fmt;

impl Debug for LeaseManifest {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Lease").field("generation", &self.generation()).finish()
    }
}
