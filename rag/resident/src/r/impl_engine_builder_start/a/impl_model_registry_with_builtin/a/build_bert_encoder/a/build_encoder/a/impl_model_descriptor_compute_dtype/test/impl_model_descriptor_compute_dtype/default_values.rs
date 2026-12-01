use crate::a::d_type::DType;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection_layer::ProjectionLayer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::convert::From;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn default_values() {
    let d = ModelDescriptor::e5_small_default(Path::new("/nonexistent"), DType::F16);
    assert_eq!(d.model_id, E5_SMALL_MODEL_ID);
    assert_eq!(d.architecture, "bert");
    assert_eq!(d.dimension, 384);
    assert_eq!(d.pooling, Pooling::Mean);
    assert_eq!(d.normalization, Normalization::L2);
    assert_eq!(d.query_prefix, "query: ");
    assert_eq!(d.passage_prefix, "passage: ");
    assert_eq!(d.max_seq_len, 512);
    assert_eq!(d.storage_dtype, DType::F16);
    assert_eq!(d.compute_dtype(DeviceClass::Cpu), DType::F32);
    assert_eq!(d.compute_dtype(DeviceClass::Gpu), DType::F32);
    assert!(d.projection_layers.is_empty());
    assert!(d.multi_vector.is_none());
    assert_eq!(d.config_path, Path::new("/nonexistent/config.json"));
    assert_eq!(
        d.weight_paths,
        vec![PathBuf::from("/nonexistent/model.safetensors")]
    );
    assert!(d.validate().is_ok());
}
