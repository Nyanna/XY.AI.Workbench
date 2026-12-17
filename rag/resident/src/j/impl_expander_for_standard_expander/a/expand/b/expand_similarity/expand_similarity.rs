use crate::j::impl_expander_for_standard_expander::a::expand::b::expand_similarity::a::cross_encoder_axis::CROSS_ENCODER_AXIS;
use crate::c::capability_set::CapabilitySet;
use crate::a::d_type_d::DTypeD;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::a::model_id::ModelId;
use crate::a::name::Name;
use crate::e::operation_config::OperationConfig;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::j::impl_expander_for_standard_expander::a::expand::a::lookup_model::lookup_model;
use crate::j::impl_expander_for_standard_expander::a::expand::a::plan_expander::plan_expander::planExpander;
use crate::j::impl_expander_for_standard_expander::a::expand::a::requirements_expander::requirementsExpander;
use crate::a::config_error::ConfigError::ZeroTopK;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::b::expand_error_expander::ExpandErrorExpander::Config;
use crate::b::expand_error_expander::ExpandErrorExpander::ScoringUnavailable;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;
use crate::b::scorer_choice::ScorerChoice::Vector;
use crate::g::task_spec::TaskSpec::Similarity;
use std::clone::Clone;
use std::cmp::Ord;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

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
                planExpander(OperationKind::Similarity, params(ResourceKind::Scorer, Any,
                Some(& index)).with_dimension(descriptor.dimension), OperationConfig {
                scorer : Some(format!("{scoring:?}")), scope : Some(scope), dtype :
                Some(descriptor.storage_dtype), precision : Some(spec.params.precision),
                ..OperationConfig::default() },), planExpander(OperationKind::TopK,
                params(ResourceKind::Scorer, Any, Some(& index)).with_top_k(top_k),
                OperationConfig { precision : Some(spec.params.precision),
                ..OperationConfig::default() },),
            ];
            Ok(("similarity", chain))
        }
        CrossEncoder(name) => {
            let chain = vec![
                planExpander(Tokenization, params(Tokenizer, CpuOnly, Some(& index),),
                OperationConfig { max_seq_len : Some(descriptor.max_seq_len), scope :
                Some(scope.clone()), precision : Some(spec.params.precision),
                ..OperationConfig::default() },), planExpander(OperationKind::Inference,
                params(ResourceKind::CrossEncoder, Any, None), OperationConfig { scorer :
                Some(name.clone()), dtype : Some(descriptor.storage_dtype), precision :
                Some(spec.params.precision), ..OperationConfig::default() },),
                planExpander(OperationKind::Similarity,
                params(ResourceKind::CrossEncoder, Any, Some(& index)).with_top_k(top_k),
                OperationConfig { scorer : Some(name.clone()), scope : Some(scope),
                precision : Some(spec.params.precision), ..OperationConfig::default()
                },),
            ];
            Ok(("similarity/cross-encoder", chain))
        }
    }
}
