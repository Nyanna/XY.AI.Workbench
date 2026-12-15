use crate::f::batch_runner::BatchRunner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::chunk_struct::Chunk;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::cpu_runner_processor::CpuRunnerProcessor;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::receive::receive;
use std::ops::Index;
use std::result::Result;
use std::thread;
use crate::a::launch::Launch::Finished;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::CpuRun;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::Write;
use std::thread::current;

impl BatchRunner<Chunk> for CpuRunnerProcessor {
    fn collect(&self, _: &mut Lane, _: ExecBatch<Chunk>, _: Result<(), EventError>) {}

    fn run(&self, _: &mut Lane, batch: &mut ExecBatch<Chunk>) -> Launch {
        assert_eq!(batch.tasks.len(), 1);
        let id = batch.tasks[0].0;
        self.events.send(CpuRun(id, current().id())).unwrap();
        receive(&self.resume.lock().unwrap());
        self.events.send(Write(id, current().id())).unwrap();
        Finished
    }
}
