use crate::f::inner_index::InnerIndex;
use crate::a::span::Span;
use std::collections::HashMap;
use std::sync::MutexGuard;
use std::time::Instant;

impl InnerIndex {
    pub(crate) fn tracked(&self) -> MutexGuard<'_, HashMap<Span, Instant>> {
        self.tracked.lock().unwrap_or_else(|e| e.into_inner())
    }
}
