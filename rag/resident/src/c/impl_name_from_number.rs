use crate::a::name::Name;
use std::string::ToString;

impl Name {
    pub(crate) fn from_number(n: u64) -> Self {
        Name::new(n.to_string())
    }
}
