use crate::j::impl_expander_for_standard_expander::a::expand::a::cross_encoder_axis::CROSS_ENCODER_AXIS;
use crate::c::capability_set::CapabilitySet;
use crate::a::config_error::ConfigError;
use crate::a::d_type::DTypeD;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::a::model_id::ModelId;
use crate::a::name::Name;
use crate::a::normalization::Normalization;
use crate::e::operation_config::OperationConfig;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pooling::Pooling;
use crate::a::precision::Precision;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::a::lookup_model::lookup_model;
use crate::j::impl_expander_for_standard_expander::a::expand::a::plan_expander::plan_expander::planExpander;
use crate::j::impl_expander_for_standard_expander::a::expand::a::requirements_expander::requirementsExpander;
use log::debug;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::config_error::ConfigError::ZeroTopK;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::pooling::Pooling::PerToken;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::b::expand_error_expander::ExpandErrorExpander::Config;
use crate::b::expand_error_expander::ExpandErrorExpander::ForeignTaskKind;
use crate::b::expand_error_expander::ExpandErrorExpander::ScoringUnavailable;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;
use crate::b::scorer_choice::ScorerChoice::Vector;
use crate::g::task_spec::TaskSpec::Other;
use crate::g::task_spec::TaskSpec::Similarity;

pub(crate) fn expand(
    task: &TaskSpec,
    models: &ModelDescriptors,
    capabilities: &CapabilitySet,
    idle: Option<&IdleNotification>,
) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
    let (label, chain) = match task {
        TaskSpec::Embedding { task, target_index } => {
            ("embedding", expand_embedding(task, target_index.as_ref(), models, idle)?)
        }
        Similarity(spec) => expand_similarity(spec, models, capabilities)?,
        Other { kind } => {
            return Err(ForeignTaskKind {
                expected: EXPECTED_TASK_KINDSExpander.to_string(),
                got: kind.clone(),
            });
        }
    };
    debug!("expand: task kind {label}, {} operations", chain.len());
    Ok(chain)
}

pub(crate) const EXPECTED_TASK_KINDSExpander: &str = "Embedding/Similarity";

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
                Tokenization,
                params(Tokenizer, CpuOnly, None),
                OperationConfig {
                    prefix: Some(prefix.clone()),
                    max_seq_len: Some(descriptor.max_seq_len),
                    ..OperationConfig::default()
                },
            ),
        );
    chain
        .push(
            planExpander(
                OperationKind::Embedding,
                params(Encoder, encoder_env, None)
                    .with_dimension(descriptor.dimension),
                OperationConfig {
                    dtype: Some(descriptor.storage_dtype),
                    ..OperationConfig::default()
                },
            ),
        );
    if descriptor.pooling != PerToken {
        chain
            .push(
                planExpander(
                    OperationKind::Pooling,
                    params(Encoder, encoder_env, None),
                    OperationConfig {
                        pooling: Some(descriptor.pooling),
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
                    OperationConfig::default(),
                ),
            );
    }
    if let Some(index) = target_index {
        chain
            .push(
                planExpander(
                    IndexWrite,
                    params(Index, encoder_env, Some(index)),
                    OperationConfig::default(),
                ),
            );
    }
    Ok(chain)
}

pub(crate) fn expand_similarity(
    spec: &SimilaritySpec,
    models: &ModelDescriptors,
    capabilities: &CapabilitySet,
) -> Result<(&'static str, Vec<PlannedOperation>), ExpandErrorExpander> {
    let descriptor = lookup_model(models, spec.model.as_str())?;
    if spec.params.top_k == 0 {
        return Err(Config(ZeroTopK));
    }
    if let CrossEncoder(name) = &spec.scorer {
        if !capabilities.contains(&Name::new(CROSS_ENCODER_AXIS), &Name::new(name)) {
            return Err(ScoringUnavailable {
                scorer: name.clone(),
            });
        }
    }
    let model = &spec.model;
    let index = spec.params.index.clone();
    let top_k = spec.params.top_k.min(u32::MAX as usize);
    let scope = spec.params.scope.clone();
    let params = |
        resource_kind: ResourceKind,
        environment: ExecutionEnvironment,
        index: Option<&IndexId>|
    {
        OperationParams::new(
            requirementsExpander(resource_kind, environment, model, index),
        )
    };
    match &spec.scorer {
        Vector(scoring) => {
            let chain = vec![
                planExpander(OperationKind::Similarity, params(ResourceKind::Scorer,
                ExecutionEnvironment::Any, Some(& index)).with_dimension(descriptor
                .dimension), OperationConfig { scorer : Some(format!("{scoring:?}")),
                scope : Some(scope), dtype : Some(descriptor.storage_dtype), precision :
                Some(spec.params.precision), ..OperationConfig::default() },),
                planExpander(OperationKind::TopK, params(ResourceKind::Scorer,
                ExecutionEnvironment::Any, Some(& index)).with_top_k(top_k),
                OperationConfig::default(),),
            ];
            Ok(("similarity", chain))
        }
        CrossEncoder(name) => {
            let chain = vec![
                planExpander(OperationKind::Tokenization, params(ResourceKind::Tokenizer,
                ExecutionEnvironment::CpuOnly, Some(& index),), OperationConfig {
                max_seq_len : Some(descriptor.max_seq_len), scope : Some(scope.clone()),
                ..OperationConfig::default() },), planExpander(OperationKind::Inference,
                params(ResourceKind::CrossEncoder, ExecutionEnvironment::Any, None),
                OperationConfig { scorer : Some(name.clone()), dtype : Some(descriptor
                .storage_dtype), ..OperationConfig::default() },),
                planExpander(OperationKind::Similarity,
                params(ResourceKind::CrossEncoder, ExecutionEnvironment::Any, Some(&
                index)).with_top_k(top_k), OperationConfig { scorer : Some(name.clone()),
                scope : Some(scope), ..OperationConfig::default() },),
            ];
            Ok(("similarity/cross-encoder", chain))
        }
    }
}
