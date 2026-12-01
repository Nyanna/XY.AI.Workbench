use crate::a::no_overflow::NO_OVERFLOW;
use crate::a::write_state::WriteState;

impl WriteState {
    pub(crate) fn reset(&mut self) {
        *self.ptr.get_mut() = 0;
        *self.overflow_min.get_mut() = NO_OVERFLOW;
        *self.overflow_flag.get_mut() = 0;
        *self.logged.get_mut() = 0;
    }
}
