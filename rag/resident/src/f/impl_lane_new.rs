use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::option::Option::None;
use std::option::Option;
use std::sync::Mutex;

impl Lane {
    pub(crate) fn new(cfg: LaneConfig, stream: Option<Box<dyn StreamBackend>>) -> Lane {
        let params = vec![0u8; cfg.param_block_size];
        let workspace = vec![0u8; cfg.workspace_size];
        Lane {
            cfg,
            stream,
            params,
            workspace,
            last_event: Mutex::new(None),
        }
    }
}
