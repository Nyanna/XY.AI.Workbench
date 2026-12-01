use crate::c::write_pointer_region::WritePointerRegion;
use crate::a::write_state::WriteState;

impl WritePointerRegion {
    pub(crate) fn state(&self) -> &WriteState {
        &self.state
    }
}
