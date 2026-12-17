use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::d::impl_ingest_batches_admit_file::a::next_for_admission::next_for_admission;
use futures::FutureExt;
use futures::channel::oneshot::channel;
use futures::executor::block_on;
use futures::stream::FuturesUnordered;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn a_later_completion_admits_work_while_the_first_is_pending() {
    let (release_first, first) = channel();
    let (release_second, second) = channel();
    let mut pending = FuturesUnordered::new();
    pending.push(first);
    pending.push(second);
    assert!(next_for_admission(& mut pending, 2).now_or_never().is_none());
    release_second.send(2).unwrap();
    assert_eq!(block_on(next_for_admission(& mut pending, 2)), Some(Ok(2)));
    assert_eq!(block_on(next_for_admission(& mut pending, 2)), None);
    let (release_third, third) = channel();
    pending.push(third);
    release_third.send(3).unwrap();
    assert_eq!(block_on(next_for_admission(& mut pending, 2)), Some(Ok(3)));
    release_first.send(1).unwrap();
    assert_eq!(block_on(next_for_admission(& mut pending, 2)), Some(Ok(1)));
}
