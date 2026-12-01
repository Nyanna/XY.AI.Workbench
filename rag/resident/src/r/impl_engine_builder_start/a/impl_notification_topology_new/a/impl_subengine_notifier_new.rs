use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::wake::Wake;

impl SubengineNotifier {
    pub(crate) fn new(wake: Wake) -> Self {
        Self { wake }
    }
}
