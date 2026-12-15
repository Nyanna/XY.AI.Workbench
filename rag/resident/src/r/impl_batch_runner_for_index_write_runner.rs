use crate::f::batch_runner::BatchRunner;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::g::index_store::IndexStore;
use crate::o::index_write_runner::IndexWriteRunner;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::n::index_write_step::index_write_step::index_write_step;
use std::result::Result;
use crate::a::launch::Launch::Finished;
use std::mem::take;

impl BatchRunner<ResidentStep> for IndexWriteRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }

    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = take(&mut batch.tasks);
        self.closer.run_each(steps, |step| {
            index_write_step(&self.store, &self.plans, self.dimension, step)
        });
        Finished
    }
}
