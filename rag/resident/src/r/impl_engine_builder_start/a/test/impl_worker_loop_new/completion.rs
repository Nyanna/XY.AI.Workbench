use crate::g::gpu_completion::GpuCompletion;
use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
use std::sync::Arc;

pub(crate) fn completion() -> Arc<GpuCompletion> {
    let topo = NotificationTopology::new(1, Arc::new(|| {}));
    Arc::new(GpuCompletion::new(topo.notifier(0).unwrap()))
}
