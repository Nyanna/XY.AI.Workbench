use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;

pub(crate) fn config(range_len: u64, max_ranges: usize) -> ExecConfig {
    ExecConfig {
        range_len,
        max_ranges,
    }
}
