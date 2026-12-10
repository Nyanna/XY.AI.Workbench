use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::d::arena_readback::ArenaReadback;
use crate::b::device_readback::DeviceReadback;
use crate::a::host_buffer::HostBuffer;
use crate::a::readback_error::ReadbackError;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn addresses_map_to_arena_offsets() {
    let bytes: Vec<u8> = (0..16).collect();
    let readback = ArenaReadback {
        region: AccessRegion::new(Arc::new(HostBuffer::new(bytes))),
        base: 0x1000,
    };
    let mut got = [0u8; 4];
    readback.read_back(Addr(0x1004), &mut got).unwrap();
    assert_eq!(got, [4, 5, 6, 7]);
    assert!(readback.read_back(Addr(0x0ffc), &mut got).is_err());
    assert!(readback.read_back(Addr(0x100e), &mut got).is_err());
}
