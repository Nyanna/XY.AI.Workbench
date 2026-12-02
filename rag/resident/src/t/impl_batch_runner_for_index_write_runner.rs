use crate::a::launch::Launch;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::t::index_write_runner::IndexWriteRunner;
use crate::t::index_write_step::index_write_step;
use crate::t::resident_engine_types::ResidentStep;
use std::result::Result;

impl BatchRunner<ResidentStep> for IndexWriteRunner {
    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = std::mem::take(&mut batch.tasks);
        self.closer.run_each(steps, |step| {
            index_write_step(&self.store, &self.plans, self.dimension, step)
        });
        Launch::Finished
    }

    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }
}

#[cfg(test)]
#[path = "test/impl_batch_runner_for_index_write_runner.rs"]
mod tests;
