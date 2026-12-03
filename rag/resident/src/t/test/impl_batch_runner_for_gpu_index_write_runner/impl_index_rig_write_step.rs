use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::g::chain_input::ChainInput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig::IndexRig;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::single_step::single_step;

impl IndexRig {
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
        let (step, task) = single_step(&data, id, OperationKind::IndexWrite, input);
        self.plans.insert(id, &task, request);
        (step, task)
    }
}
