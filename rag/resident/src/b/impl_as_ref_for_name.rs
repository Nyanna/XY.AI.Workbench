use crate::a::name::Name;
use std::convert::AsRef;

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
