use crate::g::gpu_completion::GpuCompletion;
use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn tracker() -> (GpuCompletion, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&count);
    let topo = NotificationTopology::new(
        1,
        Arc::new(move || {
            c.fetch_add(1, SeqCst);
        }),
    );
    (GpuCompletion::new(topo.notifier(0).unwrap()), count)
}
