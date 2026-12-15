use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use std::result::Result::Err;
use std::thread::scope;

#[test]
fn concurrent_empty_selects_all_fail_and_latch() {
    let s = ProfileSelector::new();
    scope(|sc| {
        for _ in 0..8 {
            sc.spawn(|| {
                assert_eq!(
                    s.select(Precision::new(128), & []),
                    Err(SelectionError::NoActiveProfile)
                );
            });
        }
    });
    assert!(s.is_locked());
}
