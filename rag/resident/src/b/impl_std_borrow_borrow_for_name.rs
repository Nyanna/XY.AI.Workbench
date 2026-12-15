use crate::a::name::Name;
use std::borrow::Borrow;

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}
