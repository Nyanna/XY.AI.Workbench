use crate::a::index_id::IndexId;

impl IndexId {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
