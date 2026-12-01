use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use std::clone::Clone;
use std::collections::HashSet;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_no_duplicates_no_loss() {
    const PRODUCERS: u32 = 4;
    const PER: u32 = 5000;
    let q = Arc::new(QQueue::new());
    let seen = Arc::new(Mutex::new(HashSet::new()));
    let mut handles = Vec::new();
    for p in 0..PRODUCERS {
        let q = q.clone();
        handles
            .push(
                thread::spawn(move || {
                    for i in 0..PER {
                        q.push(p * PER + i, 0);
                    }
                }),
            );
    }
    let total = (PRODUCERS * PER) as usize;
    let mut consumers = Vec::new();
    for _ in 0..4 {
        let q = q.clone();
        let seen = seen.clone();
        consumers
            .push(
                thread::spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        if seen.lock().unwrap().len() + local.len() >= total
                            && q.is_empty()
                        {
                            break;
                        }
                        match q.take() {
                            Some(c) => {
                                local.push(*c.meta());
                                c.complete(Ok(0));
                            }
                            None => {
                                let mut s = seen.lock().unwrap();
                                for v in local.drain(..) {
                                    assert!(s.insert(v), "duplicate {v}");
                                }
                                drop(s);
                                thread::yield_now();
                            }
                        }
                        if local.len() % 256 == 0 {
                            let mut s = seen.lock().unwrap();
                            for v in local.drain(..) {
                                assert!(s.insert(v), "duplicate {v}");
                            }
                        }
                    }
                    let mut s = seen.lock().unwrap();
                    for v in local.drain(..) {
                        assert!(s.insert(v), "duplicate {v}");
                    }
                }),
            );
    }
    for h in handles {
        h.join().unwrap();
    }
    for c in consumers {
        c.join().unwrap();
    }
    assert_eq!(seen.lock().unwrap().len(), total);
}
