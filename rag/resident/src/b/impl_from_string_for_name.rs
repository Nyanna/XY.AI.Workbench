use crate::a::name::Name;
use std::convert::From;
use std::string::String;
use std::sync::Arc;

impl From<String> for Name {
    fn from(s: String) -> Self {
        Name(Arc::from(s))
    }
}
