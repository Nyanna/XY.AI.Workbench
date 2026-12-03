use crate::a::entry_id::EntryId;
use crate::a::launch::Launch;
use crate::a::task_id::TaskId;
use crate::e::device_result::DeviceResult;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig::IndexRig;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use std::result::Result::Ok;
impl IndexRig {
    /// Runs an IndexWrite of `rows` (workspace rows) for `entries` to completion.
    pub(crate) fn write_on_gpu(
        &self,
        id: TaskId,
        entries: &[(EntryId, ChunkMeta)],
        rows: &[f32],
    ) -> (ResidentTaskHandle, DeviceResult) {
        let input = self.device_rows(rows);
        let (step, task) = self
            .write_step(
                id,
                entries,
                ChainInput::Data(StepOutput::Device(input.clone())),
            );
        let (_backend, mut lane) = gpu_lane();
        let mut batch = exec_batch(vec![step], None);
        let launched = self.runner.run(&mut lane, &mut batch);
        assert_eq!(launched, Launch::Pending, "{:?}", task.result());
        lane.record_event().unwrap().wait().unwrap();
        self.runner.collect(&mut lane, batch, Ok(()));
        (task, input)
    }
}
