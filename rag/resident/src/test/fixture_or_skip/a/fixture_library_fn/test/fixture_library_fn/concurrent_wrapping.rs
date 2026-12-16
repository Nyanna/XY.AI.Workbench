use std::thread::scope;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::ops::Index;

#[test]
    fn concurrent_wrapping() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else { return };
        let block = &fx.block;
        let expected = &bytes;
        scope(|s| {
            for i in 0..8u64 {
                s.spawn(move || {
                    let layout = LayoutLayout::contiguous(&[2], DTypeD::F32);
                    let off = (i % 4) * 8;
                    let t = unsafe { wrap_region(block, &regionLibrary(off, 8), &layout) }
                        .unwrap();
                    let from = off as usize;
                    assert_eq!(
                        t.to_host_bytes().unwrap(), expected[from..from + 8].to_vec()
                    );
                });
            }
        });
    }
