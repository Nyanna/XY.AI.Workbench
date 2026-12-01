use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::b::source_error_query::tests::assert_send_sync_query::assert_send_syncQuery;

#[test]
fn types_are_send_syncQuery() {
    assert_send_syncQuery::<SegmentId>();
    assert_send_syncQuery::<ShapeError>();
    assert_send_syncQuery::<SourceErrorQuery>();
    assert_send_syncQuery::<Query>();
    assert_send_syncQuery::<QueryBatch>();
    assert_send_syncQuery::<RamSource>();
    assert_send_syncQuery::<Workspace>();
}
