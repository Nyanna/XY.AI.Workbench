use crate::a::query::Query;

impl Query {
    pub(crate) fn dim(&self) -> u32 {
        self.dim
    }
}

#[cfg(test)]
#[path = "test/impl_query_dim.rs"]
mod tests;
