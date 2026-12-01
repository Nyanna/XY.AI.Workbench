use crate::d::addr_layout::AddrLayout;

impl AddrLayout {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
#[path = "test/impl_addr_layout_is_empty.rs"]
mod tests;
