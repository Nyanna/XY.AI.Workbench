use crate::a::d_type_d::DTypeD;
use crate::a::variant::Variant;
use crate::b::write_kernel_args::WriteKernelArgs;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) struct CallEmbedding {
    pub(crate) symbol: String,
    pub(crate) key_dtype: DTypeD,
    pub(crate) key_variant: Variant,
    pub(crate) args: WriteKernelArgs,
    pub(crate) dims: Vec<usize>,
}
