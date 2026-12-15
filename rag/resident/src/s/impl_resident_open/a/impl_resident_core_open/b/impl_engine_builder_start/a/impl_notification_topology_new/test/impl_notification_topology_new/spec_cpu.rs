use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::a::open_options_open::OpenOptionsOpen;
use std::default::Default;
use std::option::Option::None;
use std::path::PathBuf;
use std::time::Duration;

pub(crate) fn specCpu(id: &str, path: PathBuf, header: IndexHeader) -> CpuIndexSpec {
    CpuIndexSpec {
        index: IndexId::new(id),
        path,
        header,
        open: OpenOptionsOpen::default(),
        advisor: None,
        idle_after: Duration::from_secs(1),
    }
}
