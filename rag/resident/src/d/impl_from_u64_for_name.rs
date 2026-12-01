use crate::a::name::Name;
use std::convert::From;

impl From<u64> for Name {
    fn from(n: u64) -> Self {
        Name::from_number(n)
    }
}
