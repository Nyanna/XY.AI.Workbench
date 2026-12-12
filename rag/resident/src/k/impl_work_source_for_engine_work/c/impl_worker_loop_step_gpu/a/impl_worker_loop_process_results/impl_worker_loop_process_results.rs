use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::i::worker_loop::WorkerLoop;
use std::ops::FnMut;

impl WorkerLoop {
    pub(crate) fn process_results(&mut self) -> usize {
        let finished = self.completion.poll();
        let count = finished.len();
        for lane in finished {
            (self.on_finished)(lane);
        }
        count
    }
}
