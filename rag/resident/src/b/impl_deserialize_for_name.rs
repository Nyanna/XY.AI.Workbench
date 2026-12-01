use crate::a::name::Name;
use serde::Deserialize;
use serde::Deserializer;
use std::convert::From;
use std::result::Result;
use std::string::String;

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Name::from)
    }
}
