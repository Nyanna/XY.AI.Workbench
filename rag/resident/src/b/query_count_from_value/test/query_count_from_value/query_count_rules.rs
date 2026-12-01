use crate::a::batch_error_bench::BatchErrorBench;
use crate::b::query_count_from_value::query_count_from_value::query_count_from_value;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn query_count_rules() {
    assert_eq!(query_count_from_value(None, 32), Ok(8));
    assert_eq!(query_count_from_value(None, 4), Ok(4));
    assert_eq!(query_count_from_value(Some("016"), 32), Ok(16));
    assert_eq!(query_count_from_value(Some("0"), 32), Err(BatchErrorBench::Zero));
    assert!(matches!(query_count_from_value(Some(""), 32), Err(BatchErrorBench::NotNumeric { .. })));
    assert!(matches!(query_count_from_value(Some("+3"), 32), Err(BatchErrorBench::NotNumeric { .. })));
    assert!(matches!(query_count_from_value(Some(" 3"), 32), Err(BatchErrorBench::NotNumeric { .. })));
    assert!(matches!(query_count_from_value(Some("33"), 32), Err(BatchErrorBench::TooLarge { .. })));
    assert!(matches!(
        query_count_from_value(Some("99999999999999999999999"), 32),
        Err(BatchErrorBench::TooLarge { .. })
    ));
}
