use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::d::impl_write_state_claim_group::a::invalid_offset::INVALID_OFFSET;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::AddAssign;
use std::thread;
use std::vec::Vec;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite::Ok;

pub(crate) fn run_threads(capacity: u64, threads: usize, per_thread: usize, group: bool) {
    let state = WriteState::new(capacity);
    let claimed: Vec<Vec<(u64, u64)>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let state = &state;
                scope
                    .spawn(move || {
                        let mut won = Vec::new();
                        let mut i = 0usize;
                        while i < per_thread {
                            if group {
                                let lens: Vec<u64> = (0..4)
                                    .map(|k| ((t + i + k) % 7 + 1) as u64)
                                    .collect();
                                let mut out = vec![0u64; 4];
                                state.claim_group(&lens, &mut out).unwrap();
                                for (len, offset) in lens.iter().zip(&out) {
                                    if *offset != INVALID_OFFSET {
                                        won.push((*offset, *len));
                                    }
                                }
                                i += 4;
                            } else {
                                let len = ((t + i) % 7 + 1) as u64;
                                if let Ok { offset } = state.claim(len) {
                                    won.push((offset, len));
                                }
                                i += 1;
                            }
                        }
                        won
                    })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all: Vec<(u64, u64)> = claimed.into_iter().flatten().collect();
    all.sort();
    let mut pos = 0u64;
    for (offset, len) in &all {
        assert_eq!(* offset, pos, "intervals must be disjoint and gapless");
        pos += len;
    }
    let s = state.snapshot();
    assert_eq!(pos, s.valid_len());
    assert!(pos <= capacity);
    if s.overflow {
        assert_eq!(s.overflow_min, pos);
    }
}
