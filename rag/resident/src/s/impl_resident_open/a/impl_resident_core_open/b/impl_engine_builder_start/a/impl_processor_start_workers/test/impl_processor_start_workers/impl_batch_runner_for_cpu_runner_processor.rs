use crate::f::batch_runner::BatchRunner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::chunk_struct::Chunk;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::cpu_runner_processor::CpuRunnerProcessor;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::observation::Observation;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::receive::receive;
use std::ops::Index;
use std::result::Result;
use std::thread;

impl BatchRunner<Chunk> for CpuRunnerProcessor {
    fn collect(&self, _: &mut Lane, _: ExecBatch<Chunk>, _: Result<(), EventError>) {}

    fn run(&self, _: &mut Lane, batch: &mut ExecBatch<Chunk>) -> Launch {
        assert_eq!(batch.tasks.len(), 1);
        let id = batch.tasks[0].0;
        self.events.send(Observation::CpuRun(id, thread::current().id())).unwrap();
        receive(&self.resume.lock().unwrap());
        self.events.send(Observation::Write(id, thread::current().id())).unwrap();
        Launch::Finished
    }
}
