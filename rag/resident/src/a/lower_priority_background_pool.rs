#[cfg(not(target_os = "linux"))]
fn lower_priorityBackgroundPool() {
    log::warn!("lowering background worker priority is not supported on this platform");
}
