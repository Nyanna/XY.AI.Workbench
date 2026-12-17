use crate::a::precision::Precision;

/// Options shared by all operations of a Resident task.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskOptions {
    /// Relative performance–precision wish. The default is `Precision::FASTEST`.
    pub precision: Precision,
}
