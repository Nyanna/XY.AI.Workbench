use crate::f::measure::Measure;
use crate::g::measure_backend::MeasureBackend;
use std::sync::Arc;

impl MeasureBackend {
    pub(crate) fn new(measure: Arc<dyn Measure>) -> Self {
        MeasureBackend { measure }
    }
}

#[cfg(test)]
#[path = "test/impl_measure_backend_new.rs"]
mod tests;
