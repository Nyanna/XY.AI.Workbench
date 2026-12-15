use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn dtype(&self) -> DTypeD {
        self.dtype
    }
}
