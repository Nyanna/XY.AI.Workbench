use crate::a::expand_step::ExpandStep;
use crate::h::feed_step::FeedStep;
use crate::g::finished_handler::FinishedHandler;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::i::worker_loop::WorkerLoop;
use std::boxed::Box;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
impl WorkerLoop {
    pub(crate) fn new(
        completion: Arc<GpuCompletion>,
        on_finished: FinishedHandler,
        gpu_feeds: Vec<Box<dyn FeedStep>>,
        cpu_feeds: Vec<Box<dyn FeedStep>>,
        expand: Box<dyn ExpandStep>,
    ) -> Self {
        Self {
            completion,
            on_finished,
            gpu_feeds,
            cpu_feeds,
            expand,
            gpu_turn: Arc::new(Mutex::new(())),
        }
    }
}
#[cfg(test)]
#[path = "test/impl_worker_loop_new.rs"]
mod tests;
use std::option::Option::None;
