use std::cmp::PartialOrd;
use std::ops::Add;
use std::ops::Fn;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use std::thread::sleep;

pub(crate) fn wait_untilEngine(f: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !f() {
        assert!(Instant::now() < end, "condition not reached in time");
        sleep(Duration::from_millis(2));
    }
}
