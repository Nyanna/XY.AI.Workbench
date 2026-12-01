use crate::a::name::Name;
use serde::Serialize;
use serde::Serializer;
use std::result::Result;

impl Serialize for Name {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}
