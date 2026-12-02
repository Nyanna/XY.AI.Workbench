use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::encode_vector::encode_vector;
use crate::t::index_store::IndexStore;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

/// IndexWrite: one row per write-plan entry, stored with the entry's meta. `dimension`
/// applies to steps whose parameters carry none.
pub(crate) fn index_write_step(
    store: &IndexStore,
    plans: &WritePlanRegistry,
    dimension: usize,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != OperationKind::IndexWrite {
        return Err(cpu_op_error(kind, "the index resource only runs IndexWrite"));
    }
    let id = step.step.node.task_id;
    let request = plans
        .take(id)
        .ok_or_else(|| cpu_op_error(kind, format!("no write plan for task {}", id.0)))?;
    if request.index != store.id {
        return Err(ResidentTaskError::Contract(format!(
            "the write plan targets index {}, the step writes index {}",
            request.index, store.id
        )));
    }
    let Some(StepOutput::Ram(RamData::Floats(values))) = step_input(&step.step.node.input) else {
        return Err(ResidentTaskError::Contract("IndexWrite expects rows of floats".to_string()));
    };
    let dim = op.descriptor.params.dimension.unwrap_or(dimension);
    let entries = request.entries.len();
    if dim == 0 || values.len() % dim != 0 || values.len() / dim != entries {
        return Err(ResidentTaskError::Contract(format!(
            "IndexWrite: {} values are not {entries} rows of {dim}",
            values.len()
        )));
    }
    let dtype = store.index().dtype();
    let mut hits = Vec::with_capacity(entries);
    for ((entry, meta), row) in request.entries.iter().zip(values.chunks_exact(dim)) {
        let vector = encode_vector(dtype, row).map_err(|e| ResidentTaskError::Index(e.to_string()))?;
        let meta = ChunkMeta::decode(meta).map_err(|e| {
            ResidentTaskError::Contract(format!("entry {}: invalid meta: {e:?}", entry.0))
        })?;
        store.upsert(*entry, &vector, &meta).map_err(|e| ResidentTaskError::Index(e.to_string()))?;
        hits.push((*entry, 0.0));
    }
    Ok(RamData::HitList(hits))
}
