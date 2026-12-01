use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DType;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection_layer::ProjectionLayer;
use std::option::Option::None;
use std::path::Path;
use std::string::ToString;
use std::vec::Vec;

impl ModelDescriptor {
    pub(crate) fn e5_small_default(dir: &Path, storage_dtype: DType) -> ModelDescriptor {
        ModelDescriptor {
            model_id: E5_SMALL_MODEL_ID.to_string(),
            architecture: "bert".to_string(),
            dimension: 384,
            pooling: Pooling::Mean,
            normalization: Normalization::L2,
            query_prefix: "query: ".to_string(),
            passage_prefix: "passage: ".to_string(),
            storage_dtype,
            compute_dtypes: ComputeDTypes {
                cpu: DType::F32,
                gpu: DType::F32,
            },
            max_seq_len: 512,
            projection_layers: Vec::new(),
            config_path: dir.join("config.json"),
            weight_paths: vec![dir.join("model.safetensors")],
            multi_vector: None,
        }
    }
}
