use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_request::SimilarityRequest;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::op_error::op_error;
use crate::h::step_input::step_input;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::Floats;
use crate::d::scope::Scope::All;
use crate::f::step_output::StepOutput::Ram;

/// Reads and checks the Similarity step of a scorer resource on `device`. `default_index` is the
/// index the step scores when its requirements name none.
pub(crate) fn similarity_request<'a>(
    step: &'a ResidentStep,
    device: DeviceClass,
    default_index: &IndexId,
) -> Result<SimilarityRequest<'a>, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != Similarity {
        return Err(
            op_error(device, kind, "the scorer resource runs Similarity and TopK only"),
        );
    }
    let Some(Ram(Floats(query))) = step_input(&step.step.node.input)
    else {
        return Err(
            Contract("Similarity expects a query vector".to_string()),
        );
    };
    if let Some(dim) = op.descriptor.params.dimension.filter(|d| *d != query.len()) {
        return Err(
            Contract(
                format!(
                    "Similarity expects a query of {dim} values, got {}", query.len()
                ),
            ),
        );
    }
    let scoring = match op.config.scorer.as_deref() {
        None => Scoring::default(),
        Some(name) => {
            parse_scoring(name)
                .ok_or_else(|| op_error(device, kind, format!("unknown scoring {name:?}")))?
        }
    };
    let params = SimilarityParams {
        index: op
            .descriptor
            .params
            .requirements
            .index
            .clone()
            .unwrap_or_else(|| default_index.clone()),
        top_k: usize::MAX,
        scope: op.config.scope.clone().unwrap_or(All),
        scoring,
        precision: op.config.precision.unwrap_or_default(),
        extensions: Extensions::default(),
    };
    Ok(SimilarityRequest { query, params })
}

/// Inverse of the `Debug` names the expander writes into `OperationConfig::scorer`.
pub(crate) fn parse_scoring(name: &str) -> Option<Scoring> {
    [Cosine, DotProduct, NegEuclidean]
        .into_iter()
        .find(|scoring| format!("{scoring:?}") == name)
}
