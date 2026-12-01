use crate::a::query::Query;

impl Query {
    pub(crate) fn data(&self) -> &[f32] {
        &self.data
    }
}
