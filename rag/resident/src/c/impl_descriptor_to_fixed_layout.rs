use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::b::descriptor::Descriptor;
use crate::a::fixed_layout::FixedLayout;
use std::result::Result;

impl Descriptor {
    pub(crate) fn to_fixed_layout(&self) -> Result<FixedLayout, AddrLayoutError> {
        FixedLayout::new(self.start.0, self.stride, self.slot_count)
    }
}
