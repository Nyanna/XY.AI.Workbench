use crate::a::name::Name;

pub(crate) fn n(s: &str) -> Name {
    Name::new(s)
}

#[path = "n_/name_basics.rs"]
mod name_basics;
