use crate::b::advice_target::AdviceTarget;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;
use std::sync::RwLock;

/// Hint target bound later to the mapping of a lazily opened file.
/// While unbound it accepts every range and ignores it.
#[derive(Default)]
pub(crate) struct AdviceSlot {
    pub(crate) target: RwLock<Option<Arc<dyn AdviceTarget>>>,
}
