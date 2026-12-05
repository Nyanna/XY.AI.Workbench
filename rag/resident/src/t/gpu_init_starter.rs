use crate::b::subengine_notifier::SubengineNotifier;
use crate::d::load_ticket::LoadTicket;
use crate::e::init_starter::InitStarter;
use crate::h::lane_resource::GpuLaneResource;
use crate::h::op_meta::OpMeta;
use crate::t::resident_engine_types::ResidentStep;
use std::result::Result::Err;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

/// Runs every load on a thread of its own, so loading a model never blocks the feed loop, and
/// wakes the sub-engine when the load has ended.
pub(crate) fn gpu_init_starter(
    ordinal: u32,
    notifier: SubengineNotifier,
) -> InitStarter<GpuLaneResource<OpMeta, ResidentStep>> {
    Arc::new(move |ticket: LoadTicket<GpuLaneResource<OpMeta, ResidentStep>>| {
        let done = notifier.clone();
        let spawned = thread::Builder::new()
            .name(format!("gpu:{ordinal}:load"))
            .spawn(move || {
                if let Err(e) = ticket.run(Instant::now()) {
                    log::warn!("gpu:{ordinal}: loading a lane resource failed: {e:?}");
                }
                done.notify_init_done();
            });
        if let Err(e) = spawned {
            log::warn!("gpu:{ordinal}: no thread for loading a lane resource: {e}");
            notifier.notify_init_done();
        }
    })
}
