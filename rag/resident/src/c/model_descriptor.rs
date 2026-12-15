use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection_layer::ProjectionLayer;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;
use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModelDescriptor {
    pub(crate) model_id: String,
    pub(crate) architecture: String,
    pub(crate) dimension: usize,
    pub(crate) pooling: Pooling,
    pub(crate) normalization: Normalization,
    pub(crate) query_prefix: String,
    pub(crate) passage_prefix: String,
    pub(crate) storage_dtype: DTypeD,
    pub(crate) compute_dtypes: ComputeDTypes,
    pub(crate) max_seq_len: usize,
    pub(crate) projection_layers: Vec<ProjectionLayer>,
    pub(crate) config_path: PathBuf,
    pub(crate) weight_paths: Vec<PathBuf>,
    pub(crate) multi_vector: Option<MultiVectorConfig>,
}

#[cfg(test)]
#[path = "test/model_descriptor.rs"]
mod tests;
