use crate::f::index_saver::IndexSaver;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
#[cfg(test)]
use crate::g::impl_index_saver_save::a::save_outcome::tests::assert_static_index::assert_staticIndex;

#[test]
fn types_are_send_sync_staticIndex() {
    assert_staticIndex::<IndexSaver>();
    assert_staticIndex::<SaveOutcome>();
    assert_staticIndex::<SaveError>();
}
