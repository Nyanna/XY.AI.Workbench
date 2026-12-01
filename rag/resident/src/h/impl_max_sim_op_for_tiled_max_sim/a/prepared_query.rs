use crate::a::lib_tensor::LibTensor;
use std::option::Option;

pub(crate) struct PreparedQuery {
    pub(crate) tokens: usize,
    pub(crate) tensor: Option<LibTensor>,
}
