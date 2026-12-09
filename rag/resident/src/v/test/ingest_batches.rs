use super::next_for_admission;
use futures::channel::oneshot;
use futures::executor::block_on;
use futures::stream::FuturesUnordered;
use futures::FutureExt;

#[test]
fn a_later_completion_admits_work_while_the_first_is_pending() {
    let (release_first, first) = oneshot::channel();
    let (release_second, second) = oneshot::channel();
    let mut pending = FuturesUnordered::new();
    pending.push(first);
    pending.push(second);
    assert!(next_for_admission(&mut pending, 2).now_or_never().is_none());
    release_second.send(2).unwrap();
    assert_eq!(block_on(next_for_admission(&mut pending, 2)), Some(Ok(2)));
    assert_eq!(block_on(next_for_admission(&mut pending, 2)), None);

    let (release_third, third) = oneshot::channel();
    pending.push(third);
    release_third.send(3).unwrap();
    assert_eq!(block_on(next_for_admission(&mut pending, 2)), Some(Ok(3)));
    release_first.send(1).unwrap();
    assert_eq!(block_on(next_for_admission(&mut pending, 2)), Some(Ok(1)));
}
