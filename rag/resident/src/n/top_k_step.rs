use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::cpu_op_error::cpu_op_error;
use crate::c::rank_order_similarity::rank_orderSimilarity;
use crate::h::step_input::step_input;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::TopK;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;

/// TopK: the hits in rank order, at most `top_k`. A scored hit result keeps its counts and the
/// stale flag of every hit.
pub(crate) fn top_k_step(step: &ResidentStep) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != TopK {
        return Err(
            cpu_op_error(kind, "the scorer resource runs Similarity and TopK only"),
        );
    }
    let input = match step_input(&step.step.node.input) {
        Some(
            Ram(data @ (HitList(_) | RamData::ScoredHitResult(_))),
        ) => data,
        _ => {
            return Err(
                Contract("TopK expects a hit list".to_string()),
            );
        }
    };
    let top_k = op
        .descriptor
        .params
        .top_k
        .ok_or_else(|| Contract(
            "TopK step without top_k".to_string(),
        ))?;
    let rank = |mut hits: Vec<HitResult>| {
        hits.sort_by(rank_orderSimilarity);
        hits.truncate(top_k);
        hits
    };
    Ok(
        match input {
            RamData::ScoredHitResult(scored) => {
                RamData::ScoredHitResult(ScoredHitResult {
                    scored_count: scored.scored_count,
                    dropped_count: scored.dropped_count,
                    hits: rank(scored.hits.clone()),
                })
            }
            HitList(hits) => {
                let ranked = rank(
                    hits
                        .iter()
                        .map(|(id, score)| HitResult {
                            id: *id,
                            score: *score,
                            stale: false,
                        })
                        .collect(),
                );
                HitList(
                    ranked.into_iter().map(|hit| (hit.id, hit.score)).collect(),
                )
            }
            _ => {
                return Err(
                    Contract("TopK expects a hit list".to_string()),
                );
            }
        },
    )
}
