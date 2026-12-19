use crate::a::d_type_d::DTypeD;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::a::model_id::ModelId;
use crate::a::normalization::Normalization;
use crate::e::operation_config::OperationConfig;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::j::impl_expander_for_standard_expander::a::expand::a::lookup_model::lookup_model;
use crate::j::impl_expander_for_standard_expander::a::expand::a::plan_expander::plan_expander::planExpander;
use crate::j::impl_expander_for_standard_expander::a::expand::a::requirements_expander::requirementsExpander;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling as OperationKindPooling;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::pooling::Pooling::PerToken;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::operation_kind::OperationKind::Chunking;
pub(crate) fn expand_embedding(
    task: &EmbeddingTask,
    target_index: Option<&IndexId>,
    models: &ModelDescriptors,
    _idle: Option<&IdleNotification>,
) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
    let descriptor = lookup_model(models, task.model.as_str())?;
    let model = &task.model;
    let mode = task.mode;
    let prefix = match mode {
        Query => &descriptor.query_prefix,
        Passage => &descriptor.passage_prefix,
    };
    let chunking = task
        .extensions
        .get::<ChunkingConfig>()
        .copied()
        .map(|mut cfg| {
            cfg.max_tokens = cfg.max_tokens.min(descriptor.max_seq_len);
            cfg
        });
    let encoder_env = Any;
    let params = |
        resource_kind: ResourceKind,
        environment: ExecutionEnvironment,
        index: Option<&IndexId>|
    {
        OperationParams::new(
                requirementsExpander(resource_kind, environment, model, index),
            )
            .with_mode(mode)
    };
    let mut chain = Vec::with_capacity(5);
    chain
        .push(
            planExpander(
                if chunking.is_some() { Chunking } else { Tokenization },
                params(Tokenizer, CpuOnly, None),
                OperationConfig {
                    prefix: Some(prefix.clone()),
                    max_seq_len: Some(descriptor.max_seq_len),
                    chunking,
                    precision: Some(task.precision),
                    ..OperationConfig::default()
                },
            ),
        );
    chain
        .push(
            planExpander(
                Embedding,
                params(Encoder, encoder_env, None).with_dimension(descriptor.dimension),
                OperationConfig {
                    dtype: Some(descriptor.storage_dtype),
                    precision: Some(task.precision),
                    ..OperationConfig::default()
                },
            ),
        );
    if descriptor.pooling != PerToken {
        chain
            .push(
                planExpander(
                    OperationKindPooling,
                    params(Encoder, encoder_env, None),
                    OperationConfig {
                        pooling: Some(descriptor.pooling),
                        precision: Some(task.precision),
                        ..OperationConfig::default()
                    },
                ),
            );
    }
    if descriptor.normalization == Normalization::L2 {
        chain
            .push(
                planExpander(
                    L2Normalization,
                    params(Encoder, encoder_env, None),
                    OperationConfig {
                        precision: Some(task.precision),
                        ..OperationConfig::default()
                    },
                ),
            );
    }
    if chunking.is_some() {
        chain
            .push(
                planExpander(
                    IndexWrite,
                    params(Index, CpuOnly, None),
                    OperationConfig {
                        precision: Some(task.precision),
                        ..OperationConfig::default()
                    },
                ),
            );
    } else if let Some(index) = target_index {
        chain
            .push(
                planExpander(
                    IndexWrite,
                    params(Index, encoder_env, Some(index)),
                    OperationConfig {
                        precision: Some(task.precision),
                        ..OperationConfig::default()
                    },
                ),
            );
    }
    Ok(chain)
}
