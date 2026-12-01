use crate::c::check_file::a::racy_window::RACY_WINDOW;
use std::time::Duration;

#[test]
fn racy_window_is_two_seconds() {
    assert_eq!(RACY_WINDOW, Duration::from_secs(2));
}
