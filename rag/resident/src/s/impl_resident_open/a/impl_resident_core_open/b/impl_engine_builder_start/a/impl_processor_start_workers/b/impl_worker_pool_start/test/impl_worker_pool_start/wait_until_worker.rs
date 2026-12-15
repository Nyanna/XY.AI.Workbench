use std::cmp::PartialOrd;
use std::ops::Fn;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use std::thread::sleep;

pub(crate) fn wait_untilWorker(f: impl Fn() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(10), "timeout");
        sleep(Duration::from_millis(2));
    }
}
