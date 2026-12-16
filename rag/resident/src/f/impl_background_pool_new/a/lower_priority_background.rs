#[cfg(target_os = "linux")]
use libc::PRIO_PROCESS;
#[cfg(target_os = "linux")]
use libc::SYS_gettid;
#[cfg(target_os = "linux")]
use libc::id_t;
#[cfg(target_os = "linux")]
use libc::setpriority;
#[cfg(target_os = "linux")]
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
