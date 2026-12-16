use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::b::index_write_request::IndexWriteRequest;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::a::operation_kind::OperationKind::IndexWrite;
use std::clone::Clone;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

impl IndexRigIndexRig {
    /// IndexWrite step of task `id` for `entries`, with its write plan registered.
    pub(crate) fn write_step(
        &self,
        id: TaskId,
        entries: &[(EntryId, ChunkMeta)],
        input: ChainInput,
    ) -> (ResidentStep, ResidentTaskHandle) {
        let request = IndexWriteRequest {
            index: IndexId("docs".into()),
            entries: entries.iter().map(|(entry, meta)| (*entry, meta.encode())).collect(),
        };
        let texts: Vec<&str> = entries.iter().map(|_| "text").collect();
        let data = embed_task(&texts, Some(request.clone()));
        let (step, task) = single_step(&data, id, IndexWrite, input);
        self.plans.insert(id, &task, request);
        (step, task)
    }
}
