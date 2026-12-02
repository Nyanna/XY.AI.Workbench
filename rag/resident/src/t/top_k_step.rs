use crate::a::operation_kind::OperationKind;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::f::run_similarity::run_similarity::rank_orderSimilarity;
use crate::f::step_output::StepOutput;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

/// TopK: the hits in rank order, at most `top_k`.
pub(crate) fn top_k_step(step: &ResidentStep) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != OperationKind::TopK {
        return Err(cpu_op_error(kind, "the scorer resource runs Similarity and TopK only"));
    }
    let Some(StepOutput::Ram(RamData::HitList(hits))) = step_input(&step.step.node.input) else {
        return Err(ResidentTaskError::Contract("TopK expects a hit list".to_string()));
    };
    let top_k = op
        .descriptor
        .params
        .top_k
        .ok_or_else(|| ResidentTaskError::Contract("TopK step without top_k".to_string()))?;
    let mut ranked: Vec<HitResult> = hits
        .iter()
        .map(|(id, score)| HitResult { id: *id, score: *score, stale: false })
        .collect();
    ranked.sort_by(rank_orderSimilarity);
    ranked.truncate(top_k);
    Ok(RamData::HitList(ranked.into_iter().map(|hit| (hit.id, hit.score)).collect()))
}
