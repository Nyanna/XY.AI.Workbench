use crate::a::device_kind::DeviceKind;
use crate::b::expand_step::ExpandStep;
use crate::g::finished_handler::FinishedHandler;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::j::subengine_handle::SubengineHandle;
use crate::i::worker_loop::WorkerLoop;
use log::warn;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn build_worker_loop<X: ExpandStep + 'static>(
    gpu_worker: bool,
    routes: &Arc<Vec<SubengineHandle>>,
    completion: &Arc<GpuCompletion>,
    expand: X,
) -> WorkerLoop {
    let mut gpu_feeds = Vec::new();
    let mut cpu_feeds = Vec::new();
    for handle in routes.iter() {
        let gpu = handle.device() == GpuKind;
        if gpu != gpu_worker {
            continue;
        }
        let feeds = handle.feeds_for_worker();
        if gpu {
            gpu_feeds.extend(feeds);
        } else {
            cpu_feeds.extend(feeds);
        }
    }
    let routes = Arc::clone(routes);
    let on_finished: FinishedHandler = Box::new(move |mut lane| {
        for handle in routes.iter() {
            match handle.on_finished(lane) {
                Ok(()) => return,
                Err(unhandled) => lane = unhandled,
            }
        }
        warn!("finished lane with tag {} belongs to no sub-engine", lane.tag);
    });
    WorkerLoop::new(
        Arc::clone(completion),
        on_finished,
        gpu_feeds,
        cpu_feeds,
        Box::new(expand),
    )
}
