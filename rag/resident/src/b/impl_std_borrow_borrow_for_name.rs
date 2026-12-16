use std::borrow::Borrow;
use crate::a::name::Name;

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}
