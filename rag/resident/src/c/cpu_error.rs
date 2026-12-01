use crate::a::encoder_error::EncoderError;
use crate::a::index_id::IndexId;
use crate::a::kernel_error::KernelError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::model_id::ModelId;
use crate::a::pool_error::PoolError;
use crate::a::resource_key_type::ResourceKey;
use crate::b::subengine_error::SubengineError;
use std::string::String;
use std::time::Instant;

#[derive(Debug)]
pub(crate) enum CpuError {
    InvalidConfig(String),
    Subengine(SubengineError),
    UnknownModel(ModelId),
    UnknownIndex(IndexId),
    AlreadyAttached(IndexId),
    AlreadyRegistered(ModelId),
    Load(String),
    Backoff { until: Instant },
    Unavailable(ResourceKey),
    Encoder(EncoderError),
    Normalize(String),
    IndexOpen(String),
    Kernel(KernelError),
    QueryDimMismatch { query: usize, row_bytes: usize },
    Pool(PoolError),
    Lane(LaneSetError),
}
