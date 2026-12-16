use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::f32_bytes_library::f32_bytesLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::Index;

#[test]
    fn write_from_hits_only_the_subrange() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else { return };
        let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(16, 24), &layout) }.unwrap();
        let new = vec![100.0f32, 101.0, 102.0, 103.0, 104.0, 105.0];
        w.write_from(&fx.tensor(new.clone(), &[2, 3])).unwrap();
        let after = fx.read();
        assert_eq!(after[..16], bytes[..16]);
        assert_eq!(after[40..], bytes[40..]);
        assert_eq!(after[16..40].to_vec(), f32_bytesLibrary(& new));
        assert_eq!(w.to_host_bytes().unwrap(), f32_bytesLibrary(& new));
    }
