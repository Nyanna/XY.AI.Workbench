use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::wake::WakeWake;

impl SubengineNotifier {
    pub(crate) fn new(wake: WakeWake) -> Self {
        Self { wake }
    }
}
