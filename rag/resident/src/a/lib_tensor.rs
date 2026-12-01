use candle_core::Tensor;
use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct LibTensor {
    pub(crate) tensor: Tensor,
    pub(crate) borrowed: bool,
}
