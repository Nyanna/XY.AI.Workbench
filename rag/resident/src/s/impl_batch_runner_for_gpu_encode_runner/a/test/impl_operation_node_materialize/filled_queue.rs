use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn filled_queue() -> (
    Queue<u32, u32, (), ()>,
    Vec<
        crate::c::ticket::Ticket<
            u32,
            u32,
            (),
            (),
        >,
    >,
) {
    let queue = Queue::new();
    let tickets = [1, 2, 1, 3, 1]
        .into_iter()
        .enumerate()
        .map(|(i, meta)| queue.push(meta, i as u32))
        .collect();
    (queue, tickets)
}
