use crate::a::name::Name;
use std::convert::From;

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        Name::new(s)
    }
}
