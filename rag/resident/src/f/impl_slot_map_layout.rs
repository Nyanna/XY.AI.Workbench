use crate::d::addr_layout::AddrLayout;
use crate::e::slot_map::SlotMap;

impl SlotMap {
    pub(crate) fn layout(&self) -> &AddrLayout {
        &self.layout
    }
}
