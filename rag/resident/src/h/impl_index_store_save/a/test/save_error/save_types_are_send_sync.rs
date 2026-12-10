use crate::f::index_saver::IndexSaver;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn save_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<IndexSaver>();
    check::<SaveOutcome>();
    check::<SaveError>();
}
