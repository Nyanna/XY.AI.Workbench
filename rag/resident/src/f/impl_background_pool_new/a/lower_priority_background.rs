use log::warn;

#[cfg(target_os = "linux")]
pub(crate) fn lower_priorityBackground() {
    let rc = unsafe {
        let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, tid, 19)
    };
    if rc != 0 {
        log::warn!(
            "failed to set nice value 19 for background worker: {}",
            std::io::Error::last_os_error()
        );
    }
}
