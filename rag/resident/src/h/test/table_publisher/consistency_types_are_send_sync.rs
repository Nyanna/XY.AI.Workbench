use crate::e::index_writer::IndexWriter;
use crate::h::table_publisher::TablePublisher;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn consistency_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<TablePublisher>();
    check::<IndexWriter>();
}
