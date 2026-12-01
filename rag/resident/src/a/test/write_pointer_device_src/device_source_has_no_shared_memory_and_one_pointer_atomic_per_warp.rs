use crate::a::write_pointer_device_src::WRITE_POINTER_DEVICE_SRC;
use std::iter::Iterator;

#[test]
fn device_source_has_no_shared_memory_and_one_pointer_atomic_per_warp() {
    assert!(! WRITE_POINTER_DEVICE_SRC.contains("extern __shared__"));
    assert!(! WRITE_POINTER_DEVICE_SRC.contains("__shared__"));
    for token in [
        "struct WriteState",
        "wp_claim(",
        "wp_claim_warp(",
        "__activemask",
        "__shfl_up_sync",
        "atomicMin",
        "sizeof(WriteState) == 32",
    ] {
        assert!(WRITE_POINTER_DEVICE_SRC.contains(token), "missing {token}");
    }
    let warp = WRITE_POINTER_DEVICE_SRC
        .split("unsigned long long wp_claim_warp(")
        .nth(1)
        .unwrap();
    assert_eq!(warp.matches("atomicAdd").count(), 1);
    assert_eq!(warp.matches("atomicAdd(&s->ptr").count(), 1);
}
