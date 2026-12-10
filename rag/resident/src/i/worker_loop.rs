use crate::b::expand_step::ExpandStep;
use crate::h::feed_step::FeedStep;
use crate::g::finished_handler::FinishedHandler;
use crate::g::gpu_completion::GpuCompletion;
use std::boxed::Box;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct WorkerLoop {
    pub(crate) completion: Arc<GpuCompletion>,
    pub(crate) on_finished: FinishedHandler,
    pub(crate) gpu_feeds: Vec<Box<dyn FeedStep>>,
    pub(crate) cpu_feeds: Vec<Box<dyn FeedStep>>,
    pub(crate) expand: Box<dyn ExpandStep>,
    pub(crate) gpu_turn: Arc<Mutex<()>>,
}

#[cfg(test)]
#[path = "test/worker_loop.rs"]
mod tests;
