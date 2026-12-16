use crate::c::encoder::Encoder;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;

impl Encoder {
    pub(crate) fn output_dim(&self) -> usize {
        self.projection
            .as_ref()
            .map_or_else(|| self.model.dimension(), |p| p.output_dim())
    }
}

#[cfg(test)]
#[path = "test/impl_encoder_output_dim.rs"]
mod tests;
