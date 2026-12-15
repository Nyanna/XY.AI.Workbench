use crate::e::abort::Abort;
use crate::d::abort_cause::AbortCause;
use crate::a::evict_key::EvictKey;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::c::table_swap_error::TableSwapError;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::Some;
use crate::c::table_swap_error::TableSwapError::NoTable;
use crate::d::abort_cause::AbortCause::Table;

#[test]
fn outcome_merge_keeps_first_abort() {
    let abort = |k| Abort {
        key: EvictKey(k),
        cause: Table(NoTable),
    };
    let mut total = EvictionOutcome::default();
    total
        .merge(EvictionOutcome {
            aborted: Some(abort(1)),
            skipped: vec![EvictKey(8)],
            ..Default::default()
        });
    total
        .merge(EvictionOutcome {
            aborted: Some(abort(2)),
            skipped: vec![EvictKey(9)],
            ..Default::default()
        });
    assert_eq!(total.aborted, Some(abort(1)));
    assert_eq!(total.skipped, vec![EvictKey(8), EvictKey(9)]);
}
