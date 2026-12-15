use std::ops::Fn;
use std::thread;
use std::time::Duration;
use std::thread::sleep;

pub(crate) fn wait_untilLane(cond: impl Fn() -> bool) {
    for _ in 0..2000 {
        if cond() {
            return;
        }
        sleep(Duration::from_millis(1));
    }
    panic!("condition not reached");
}
