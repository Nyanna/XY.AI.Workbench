use crate::a::extensions::Extensions;
use crate::a::operation_kind::OperationKind;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::d::ram_data::RamData;
use crate::d::scope::Scope;
use crate::e::similarity_params::SimilarityParams;
use crate::f::run_similarity::run_similarity::run_similarity;
use crate::f::step_output::StepOutput;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::index_store::IndexStore;
use crate::t::parse_scoring::parse_scoring;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::clone::Clone;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
/// Similarity: one query vector against every candidate of the store, in rank order.
pub(crate) fn similarity_step(
    store: &IndexStore,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != OperationKind::Similarity {
        return Err(
            cpu_op_error(kind, "the scorer resource runs Similarity and TopK only"),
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
                .ok_or_else(|| cpu_op_error(kind, format!("unknown scoring {name:?}")))?
        }
    };
    let params = SimilarityParams {
        index: op
            .descriptor
            .params
            .requirements
            .index
            .clone()
            .unwrap_or_else(|| store.id.clone()),
        top_k: usize::MAX,
        scope: op.config.scope.clone().unwrap_or(Scope::All),
        scoring,
        precision: op.config.precision.unwrap_or_default(),
        extensions: Extensions::default(),
    };
    let output = run_similarity(store, std::slice::from_ref(query), &params)
        .map_err(|e| cpu_op_error(kind, e.to_string()))?;
    let hits = output.per_query.into_iter().next().unwrap_or_default();
    Ok(RamData::HitList(hits.into_iter().map(|hit| (hit.id, hit.score)).collect()))
}
