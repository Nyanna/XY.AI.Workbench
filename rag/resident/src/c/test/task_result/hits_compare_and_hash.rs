use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use crate::c::task_result::tests::h_::h;
use std::clone::Clone;
use crate::c::task_result::TaskResult::Hits;

#[test]
fn hits_compare_and_hash() {
    let hit = HitResult {
        id: EntryId(3),
        score: 0.5,
        stale: false,
    };
    let a = Hits(vec![hit]);
    let b = a.clone();
    assert_eq!(a, b);
    assert_eq!(h(& a), h(& b));
    assert_ne!(
        a, TaskResult::Hits(vec![HitResult { id : EntryId(3), score : 0.6, stale : false }])
    );
    let stale = Hits(vec![HitResult { stale : true, ..hit }]);
    assert_ne!(a, stale);
    assert_ne!(h(& a), h(& stale));
}
