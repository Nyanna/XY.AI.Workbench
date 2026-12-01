use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use std::clone::Clone;
use std::convert::Into;

#[test]
fn backend_errors_pass_through_unchanged() {
    let b = MemBackendMemory::failing(8, "transfer failed");
    let r = AccessRegion::new(b.clone());
    let mut out = [0u8; 2];
    assert_eq!(
        r.read(0, & mut out).unwrap_err(), AccessError::Backend("transfer failed".into())
    );
    assert_eq!(
        r.write(0, & [1]).unwrap_err(), AccessError::Backend("transfer failed".into())
    );
    assert_eq!(b.calls(), 2);
}
