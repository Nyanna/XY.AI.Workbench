use crate::j::subengine_handle::SubengineHandle;
#[cfg(test)]
use crate::j::subengine_handle::tests::assert_send_sync_subengine::assert_send_syncSubengine;

#[test]
fn handle_is_send_and_sync() {
    assert_send_syncSubengine::<SubengineHandle>();
}
