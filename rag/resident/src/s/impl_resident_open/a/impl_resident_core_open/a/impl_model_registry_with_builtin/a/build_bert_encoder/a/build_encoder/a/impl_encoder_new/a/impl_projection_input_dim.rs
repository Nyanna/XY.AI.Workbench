use crate::a::projection::Projection;

impl Projection {
    pub(crate) fn input_dim(&self) -> usize {
        self.input_dim
    }
}

#[cfg(test)]
#[path = "test/impl_projection_input_dim.rs"]
mod tests;
