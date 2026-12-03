use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::scoring::Scoring;
use crate::d::ram_data::RamData;
use crate::d::scope::Scope;
use crate::e::similarity_params::SimilarityParams;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::op_error::op_error;
use crate::t::parse_scoring::parse_scoring;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

/// A Similarity step's query vector with the parameters it scores by; every candidate is wanted
/// (`top_k` is unbounded), the TopK step trims.
pub(crate) struct SimilarityRequest<'a> {
    pub(crate) query: &'a [f32],
    pub(crate) params: SimilarityParams,
}

/// Reads and checks the Similarity step of a scorer resource on `device`. `default_index` is the
/// index the step scores when its requirements name none.
pub(crate) fn similarity_request<'a>(
    step: &'a ResidentStep,
    device: DeviceClass,
    default_index: &IndexId,
) -> Result<SimilarityRequest<'a>, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != OperationKind::Similarity {
        return Err(
            op_error(device, kind, "the scorer resource runs Similarity and TopK only"),
        );
    }
    let Some(StepOutput::Ram(RamData::Floats(query))) = step_input(&step.step.node.input)
    else {
        return Err(
            ResidentTaskError::Contract("Similarity expects a query vector".to_string()),
        );
    };
    if let Some(dim) = op.descriptor.params.dimension.filter(|d| *d != query.len()) {
        return Err(
            ResidentTaskError::Contract(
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
        scope: op.config.scope.clone().unwrap_or(Scope::All),
        scoring,
        precision: op.config.precision.unwrap_or_default(),
        extensions: Extensions::default(),
    };
    Ok(SimilarityRequest { query, params })
}
