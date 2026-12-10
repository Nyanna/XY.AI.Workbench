use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::c::queue_consumer::QueueConsumer;
use crate::a::ring::Ring;
use crate::b::ring_rx::RingRx;
use crate::b::ring_tx::RingTx;
use crate::c::write_producer::WriteProducer;
use std::cell::UnsafeCell;
use std::clone::Clone;
use std::cmp::Ord;
use std::iter::Iterator;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

/// Creates the queue pair. A capacity of 0 becomes 1.
pub(crate) fn channel(
    write_capacity: usize,
    hit_capacity: usize,
) -> (WriteProducer, HitProducer, QueueConsumer) {
    let (write_tx, write_rx) = ring_pair(write_capacity);
    let (hit_tx, hit_rx) = ring_pair(hit_capacity);
    (
        WriteProducer { tx: write_tx },
        HitProducer { tx: hit_tx },
        QueueConsumer {
            writes: write_rx,
            hits: hit_rx,
        },
    )
}

pub(crate) fn ring_pair<T>(capacity: usize) -> (RingTx<T>, RingRx<T>) {
    let capacity = capacity.max(1);
    let buf = (0..capacity)
        .map(|_| UnsafeCell::new(MaybeUninit::uninit()))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let ring = Arc::new(Ring {
        buf,
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
    });
    (RingTx { ring: ring.clone() }, RingRx { ring })
}

#[cfg(test)]
#[path = "test/channel_fn.rs"]
mod tests;
