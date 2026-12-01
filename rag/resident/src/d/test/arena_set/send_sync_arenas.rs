use crate::d::arena_set::ArenaSet;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncArenas() {
    fn assert_ss<T: Send + Sync>() {}
    assert_ss::<ArenaSet>();
}
