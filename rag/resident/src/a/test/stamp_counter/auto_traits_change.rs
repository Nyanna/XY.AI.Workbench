use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
#[cfg(test)]
use crate::a::stamp_counter::tests::assert_copy::assert_copy;
#[cfg(test)]
use crate::a::stamp_counter::tests::assert_send_sync_change::assert_send_syncChange;

#[test]
fn auto_traitsChange() {
    assert_send_syncChange::<StampCounter>();
    assert_send_syncChange::<Stamp>();
    assert_copy::<Stamp>();
}
