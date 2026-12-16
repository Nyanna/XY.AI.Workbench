use crate::a::notifier_worker::NotifierWorker;
use crate::c::shared_worker::SharedWorker;
use crate::b::work_source::WorkSource;
use crate::a::step_worker::StepWorker::Idle;
use crate::a::step_worker::StepWorker::Worked;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn worker_loopWorker(shared: Arc<SharedWorker>, index: usize) {
    loop {
        if shared.stop.load(SeqCst) {
            return;
        }
        let epoch = shared.notifier.epoch();
        let step = catch_unwind(AssertUnwindSafe(|| shared.source.run_once(index)));
        match step {
            Ok(Idle) => {
                if shared.stop.load(SeqCst) {
                    return;
                }
                shared.notifier.park_while_unchanged(epoch, &shared.stop);
            }
            Ok(Worked) | Err(_) => {}
        }
    }
}
