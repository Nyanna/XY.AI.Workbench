use crate::a::entry_id::EntryId;
use crate::a::report_options::ReportOptions;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;
use std::string::String;
use std::sync::Arc;

/// Report settings for a Similarity task with a scored-hit result.
#[derive(Clone)]
pub(crate) struct ReportConfig {
    pub(crate) options: ReportOptions,
    pub(crate) source_link: Arc<dyn Fn(EntryId) -> Option<String> + Send + Sync>,
}
