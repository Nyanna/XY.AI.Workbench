use crate::d::ram_data::RamData;
use crate::f::run_similarity::run_similarity::run_similarity;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::device_class::DeviceClass;
use crate::t::index_store::IndexStore;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::similarity_request::similarity_request;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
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
