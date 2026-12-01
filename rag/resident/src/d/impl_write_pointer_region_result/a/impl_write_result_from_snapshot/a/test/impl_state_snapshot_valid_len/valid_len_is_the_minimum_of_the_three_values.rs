use crate::a::no_overflow::NO_OVERFLOW;
use crate::a::state_snapshot::StateSnapshot;

#[test]
fn valid_len_is_the_minimum_of_the_three_values() {
    let cases = [
        (10, 20, 30, 10),
        (20, 10, 30, 10),
        (20, 30, 10, 10),
        (NO_OVERFLOW, 7, 9, 7),
        (NO_OVERFLOW, 12, 9, 9),
        (0, 12, 9, 0),
    ];
    for (overflow_min, ptr, capacity, expected) in cases {
        let s = StateSnapshot {
            ptr,
            overflow_min,
            capacity,
            overflow: overflow_min != NO_OVERFLOW,
        };
        assert_eq!(s.valid_len(), expected);
    }
}
