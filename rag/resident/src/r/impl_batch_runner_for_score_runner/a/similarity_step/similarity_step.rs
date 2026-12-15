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
use crate::a::scoring::Scoring;
use crate::n::cpu_scoring_calibration::CpuScoringCalibration;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::run_similarity_with;
use crate::a::device_class::DeviceClass::Cpu;
use crate::a::scoring::Scoring::Cosine;
use crate::d::ram_data::RamData::HitList;
use log::debug;
/// Similarity: one query vector against every candidate of the store, in rank order.
pub(crate) fn similarity_step(
    store: &IndexStore,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    similarity_step_with(store, step, None)
}
pub(crate) fn similarity_step_with(
    store: &IndexStore,
    step: &ResidentStep,
    calibration: Option<&CpuScoringCalibration>,
) -> Result<RamData, ResidentTaskError> {
    let kind = step.step.node.operation.kind();
    let request = similarity_request(step, Cpu, &store.id)?;
    let queries = [request.query.to_vec()];
    if calibration.is_some() && request.params.scoring != Cosine {
        return Err(
            cpu_op_error(kind, "CPU scoring calibration covers cosine only".to_string()),
        );
    }
    let calibrated = calibration;
    let output = if let Some(calibration) = calibrated {
        if !calibration.supports_layout(request.query.len(), store.index().dtype()) {
            return Err(
                cpu_op_error(
                    kind,
                    "CPU cosine calibration does not support this layout".to_string(),
                ),
            );
        }
        let dispatch = calibration
            .select(request.params.precision)
            .map_err(|error| cpu_op_error(kind, error))?;
        let result = run_similarity_with(
            store,
            &queries,
            &request.params,
            |query, row| {
                let mut out = [0.0];
                dispatch.kernel.score(query, row, query.len(), &mut out);
                out[0]
            },
        );
        if result
            .as_ref()
            .is_ok_and(|output| output.per_query.iter().any(|hits| !hits.is_empty()))
        {
            debug!(
                "device=cpu stage=similarity requested={} position={} profiles={} status={:?} kernel={}",
                request.params.precision.level(), dispatch.position.level(), dispatch
                .eligible, dispatch.status, dispatch.name
            );
        }
        result
    } else {
        run_similarity(store, &queries, &request.params)
    }
        .map_err(|e| cpu_op_error(kind, e.to_string()))?;
    let hits = output.per_query.into_iter().next().unwrap_or_default();
    Ok(HitList(hits.into_iter().map(|hit| (hit.id, hit.score)).collect()))
}
