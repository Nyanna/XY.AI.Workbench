use crate::a::eviction_error::EvictionError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::convert::From;
use std::string::ToString;
use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::e::gpu_manager_error::GpuManagerError::Arena;

#[test]
fn exhaustion_errors_keep_their_numbers() {
    let arena = Arena(Exhausted {
        requested: 9,
        available: 3,
    });
    assert_eq!(
        IndexOpError::from(arena), IndexOpError::ArenaExhausted { requested : 9,
        available : 3 }
    );
    assert_eq!(
        IndexOpError::from(EvictionError::Exhausted { requested : 5, available : 1 }),
        IndexOpError::ArenaExhausted { requested : 5, available : 1 }
    );
    assert_eq!(
        IndexOpError::ArenaExhausted { requested : 1, available : 0 } .to_string(),
        "Arena erschöpft"
    );
}
