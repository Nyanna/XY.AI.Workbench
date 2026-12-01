use crate::a::name::Name;

impl Name {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
