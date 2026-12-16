#[cfg(not(target_os = "linux"))]
use log::warn;

#[cfg(not(target_os = "linux"))]
fn lower_priorityBackgroundPool() {
    warn!("lowering background worker priority is not supported on this platform");
}
