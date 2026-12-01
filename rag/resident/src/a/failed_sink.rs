use std::string::String;

/// Stands in for a device that is not retained; every write fails.
pub(crate) struct FailedSink(pub(crate) String);
