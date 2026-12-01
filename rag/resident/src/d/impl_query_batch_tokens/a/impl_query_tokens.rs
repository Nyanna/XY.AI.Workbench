use crate::a::query::Query;

impl Query {
    pub(crate) fn tokens(&self) -> usize {
        self.data.len() / self.dim as usize
    }
}
