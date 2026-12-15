use crate::b::advice_target::AdviceTarget;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::a::open_options_open::OpenOptionsOpen;
use std::clone::Clone;
use std::option::Option;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub(crate) struct CpuIndexSpec {
    pub(crate) index: IndexId,
    pub(crate) path: PathBuf,
    pub(crate) header: IndexHeader,
    pub(crate) open: OpenOptionsOpen,
    pub(crate) advisor: Option<Arc<dyn AdviceTarget>>,
    pub(crate) idle_after: Duration,
}
