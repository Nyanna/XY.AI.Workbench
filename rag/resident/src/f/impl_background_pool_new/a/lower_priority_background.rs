use libc::PRIO_PROCESS;
use libc::SYS_gettid;
use libc::id_t;
use libc::setpriority;
use libc::syscall;
use log::warn;

#[cfg(target_os = "linux")]
pub(crate) fn lower_priorityBackground() {
    let rc = unsafe {
        let tid = syscall(SYS_gettid) as id_t;
        setpriority(PRIO_PROCESS, tid, 19)
    };
    if rc != 0 {
        warn!(
            "failed to set nice value 19 for background worker: {}",
            std::io::Error::last_os_error()
        );
    }
}
