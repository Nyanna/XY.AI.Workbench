use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::j::cpu_subengine::CpuSubengine;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::o::tokenize_runner::TokenizeRunner;
use crate::r::impl_batch_runner_for_tokenize_runner::a::tokenize_step::tokenize_step::tokenize_step;
use crate::a::launch::Launch::Finished;
use std::mem::take;
use std::result::Result;
use crate::r::impl_resident_index_file::run_file_task::run_file_task;
impl BatchRunner<ResidentStep> for TokenizeRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {}
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = take(&mut batch.tasks);
        let ctx = CpuContext::new(&self.sub, lane);
        let (files, texts): (Vec<_>, Vec<_>) = steps
            .into_iter()
            .partition(|step| {
                matches!(
                    step.step.node.input, crate ::g::chain_input::ChainInput::File(_)
                )
            });
        self.closer.run_each(texts, |step| tokenize_step(&ctx, step));
        for step in files {
            run_file_task(&self.closer, &ctx, step);
        }
        Finished
    }
}
