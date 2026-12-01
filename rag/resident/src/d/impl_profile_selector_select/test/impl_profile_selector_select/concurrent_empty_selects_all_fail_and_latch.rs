use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use std::result::Result::Err;

#[test]
fn concurrent_empty_selects_all_fail_and_latch() {
    let s = ProfileSelector::new();
    std::thread::scope(|sc| {
        for _ in 0..8 {
            sc.spawn(|| {
                assert_eq!(s.select(0.5, &[]), Err(SelectionError::NoActiveProfile));
            });
        }
    });
    assert!(s.is_locked());
}
