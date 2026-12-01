use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use serde::Serialize;
use serde::Serializer;
use std::result::Result;

impl Serialize for CapabilitySet {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}
