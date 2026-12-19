use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::meta_error::MetaError;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::a::resident_error::ResidentError;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::stamp::Stamp;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::c::cpu_op_error::cpu_op_error;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::h::step_input::step_input;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::b::resident_task_error::ResidentTaskError::Index as ResidentTaskErrorIndex;
use crate::f::step_output::StepOutput::Ram;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::payload_ref::PayloadRef;
use crate::e::check_entry_owner::check_entry_owner;
use crate::g::chain_input::ChainInput::FileWrite;
pub(crate) fn index_write_step(
    store: &IndexStore,
    plans: &WritePlanRegistry,
    dimension: usize,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    index_write_step_for(&store.id, store, plans, dimension, step)
}
pub(crate) fn index_write_step_for(
    index_id: &IndexId,
    index: &dyn Index,
    plans: &WritePlanRegistry,
    dimension: usize,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != IndexWrite {
        return Err(cpu_op_error(kind, "the index resource only runs IndexWrite"));
    }
    let id = step.step.node.task_id;
    let request = plans
        .take(id)
        .ok_or_else(|| cpu_op_error(kind, format!("no write plan for task {}", id.0)))?;
    if request.index != *index_id {
        return Err(
            Contract(
                format!(
                    "the write plan targets index {}, the step writes index {}", request
                    .index, index_id
                ),
            ),
        );
    }
    write_rows(index, request.entries, dimension, step)
}
pub(crate) fn file_index_write_step(
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let FileWrite(_, batch) = &step.step.node.input else {
        return Err(Contract("IndexWrite expects a file write plan".into()));
    };
    write_rows(
        batch.store.as_ref(),
        batch.entries.clone(),
        batch.store.store.header.dimension,
        step,
    )
}
fn write_rows(
    index: &dyn Index,
    plan: Vec<(EntryId, Vec<u8>)>,
    dimension: usize,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let Some(Ram(Floats(values))) = step_input(&step.step.node.input) else {
        return Err(Contract("IndexWrite expects rows of floats".to_string()));
    };
    let dim = op.descriptor.params.dimension.unwrap_or(dimension);
    let entries = plan.len();
    if dim == 0 || values.len() % dim != 0 || values.len() / dim != entries {
        return Err(
            Contract(
                format!(
                    "IndexWrite: {} values are not {entries} rows of {dim}", values.len()
                ),
            ),
        );
    }
    let mut hits = Vec::with_capacity(entries);
    for ((entry, meta), row) in plan.iter().zip(values.chunks_exact(dim)) {
        let vector = encode_vector(index.dtype(), row)
            .map_err(|e| ResidentTaskErrorIndex(e.to_string()))?;
        let decoded = ChunkMeta::decode(meta)
            .map_err(|e| Contract(format!("entry {}: invalid meta: {e:?}", entry.0)))?;
        check_entry_owner(index, *entry, &decoded)
            .map_err(|e| ResidentTaskErrorIndex(e.to_string()))?;
        index
            .write(
                *entry,
                PayloadRef {
                    vector: &vector,
                    meta,
                },
            )
            .map_err(|e| ResidentTaskErrorIndex(format!("{e:?}")))?;
        hits.push((*entry, 0.0));
    }
    Ok(HitList(hits))
}
