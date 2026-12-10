use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_request::SimilarityRequest;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::cpu_op_error::cpu_op_error;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::run_similarity;
use crate::n::similarity_request_fn::similarity_request;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

/// Similarity: one query vector against every candidate of the store, in rank order.
pub(crate) fn similarity_step(
    store: &IndexStore,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let kind = step.step.node.operation.kind();
    let request = similarity_request(step, DeviceClass::Cpu, &store.id)?;
    let output = run_similarity(
            store,
            std::slice::from_ref(&request.query.to_vec()),
            &request.params,
        )
        .map_err(|e| cpu_op_error(kind, e.to_string()))?;
    let hits = output.per_query.into_iter().next().unwrap_or_default();
    Ok(RamData::HitList(hits.into_iter().map(|hit| (hit.id, hit.score)).collect()))
}
