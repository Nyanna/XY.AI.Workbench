use crate::a::clock::Clock;
use crate::a::monotonic_clock::MonotonicClock;

#[test]
fn monotonic_clock_does_not_decrease() {
    let clock = MonotonicClock::new();
    let mut last = clock.now_ns();
    for _ in 0..1000 {
        let now = clock.now_ns();
        assert!(now >= last);
        last = now;
    }
}
