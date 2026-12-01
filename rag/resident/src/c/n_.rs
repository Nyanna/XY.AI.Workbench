use crate::a::name::Name;

pub(crate) fn n(s: &str) -> Name {
    Name::new(s)
}

#[cfg(test)]
#[path = "test/n_.rs"]
mod tests;
