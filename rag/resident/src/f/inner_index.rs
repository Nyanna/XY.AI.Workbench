use crate::b::advice_target::AdviceTarget;
use crate::e::index_slot::IndexSlot;
use crate::a::span::Span;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

pub(crate) struct InnerIndex {
    pub(crate) index: IndexSlot,
    pub(crate) advisor: Option<Arc<dyn AdviceTarget>>,
    pub(crate) idle_after: Duration,
    pub(crate) tracked: Mutex<HashMap<Span, Instant>>,
}
