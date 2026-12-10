use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::host_buffer::HostBuffer;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn host_buffer_read_your_writes() {
    let region = AccessRegion::new(Arc::new(HostBuffer::new(vec![0; 4])));
    region.write(1, &[7, 8]).unwrap();
    let mut out = [0u8; 4];
    region.read(0, &mut out).unwrap();
    assert_eq!(out, [0, 7, 8, 0]);
    assert!(
        matches!(region.read(3, & mut [0u8; 2]), Err(AccessError::OutOfBounds { .. }))
    );
}
