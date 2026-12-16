use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::c::segment_spec::SegmentSpec;
use crate::a::slot_kernel::SlotKernel;
use crate::d::addr_layout::AddrLayout::Fixed;
use std::option::Option;

pub(crate) fn fixed_slot(spec: &SegmentSpec, addr: u64) -> Option<SlotKernel> {
    let layout = FixedLayout::new(spec.start().0, spec.slot_stride(), spec.slot_count())
        .ok()?;
    Fixed(layout).slot_of(Addr(addr))
}
