use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;

impl SubengineCore {
    pub(crate) fn is_active(&self) -> bool {
        lock(&self.state).active
    }
}
