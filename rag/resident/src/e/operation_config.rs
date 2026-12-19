use crate::a::d_type_d::DTypeD;
use crate::a::pooling::Pooling;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::string::String;
use crate::a::chunking_config::ChunkingConfig;
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct OperationConfig {
    pub(crate) scorer: Option<String>,
    pub(crate) pooling: Option<Pooling>,
    pub(crate) prefix: Option<String>,
    pub(crate) max_seq_len: Option<usize>,
    pub(crate) chunking: Option<ChunkingConfig>,
    pub(crate) dtype: Option<DTypeD>,
    pub(crate) scope: Option<Scope>,
    /// The task-wide precision wish, independent of placement.
    pub(crate) precision: Option<Precision>,
}
