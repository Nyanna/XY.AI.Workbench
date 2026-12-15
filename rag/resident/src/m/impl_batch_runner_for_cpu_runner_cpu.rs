use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::l::cpu_payload::CpuPayload;
use crate::k::cpu_runner_cpu::CpuRunnerCpu;
use crate::j::cpu_subengine::CpuSubengine;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::row_span::RowSpan;
use log::warn;
use std::option::Option::None;
use std::result::Result;
use std::vec::Vec;
use crate::a::launch::Launch::Finished;
use std::mem::replace;

impl<P: CpuPayload> BatchRunner<P> for CpuRunnerCpu<P> {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<P>,
        _result: Result<
            (),
            EventError,
        >,
    ) {
        warn!(
            "cpu runner: collect called for a batch that always finishes synchronously"
        );
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<P>) -> Launch {
        let owned = replace(
            batch,
            ExecBatch {
                tasks: Vec::new(),
                spans: Vec::new(),
                batches: None,
            },
        );
        let ctx = CpuContext::new(&self.sub, lane);
        P::execute_batch(owned, &ctx);
        Finished
    }
}
