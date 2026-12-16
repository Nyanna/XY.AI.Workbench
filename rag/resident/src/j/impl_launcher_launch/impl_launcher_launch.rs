use crate::b::launch_args::LaunchArgs;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::j::impl_launcher_launch::a::launch_lane::LaunchLane;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::a::shape_class::ShapeClass;
use crate::h::table_guard::TableGuard;
use crate::d::launch_error::LaunchError::Kernel;
use crate::d::launch_error::LaunchError::NotAvailable;
use crate::a::launch_mode::LaunchMode::Direct;
use crate::a::launch_mode::LaunchMode::GraphCapture;
use crate::a::launch_mode::LaunchMode::Persistent;
use log::trace;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl Launcher {
    pub(crate) fn launch<W>(
        &self,
        mode: LaunchMode,
        key: &LaunchKey,
        lane: &dyn LaunchLane<W>,
        item: &W,
    ) -> Result<LaunchReport, LaunchError> {
        match mode {
            Direct => {}
            GraphCapture => {
                return Err(NotAvailable {
                    mode,
                    reason: GRAPH_CAPTURE_DISABLED.to_string(),
                });
            }
            Persistent => {
                return Err(NotAvailable {
                    mode,
                    reason: PERSISTENT_DISABLED.to_string(),
                });
            }
        }
        let productive = !self.first_launch(key)?;
        let (args, _guard) = self.pin()?;
        trace!(
            "launch operation={} shape={} epoch={} root={} productive={}", key.operation,
            key.shape.get(), args.epoch, args.root, productive
        );
        lane.launch(item, &args).map_err(Kernel)?;
        Ok(LaunchReport { args, productive })
    }
}

pub(crate) const GRAPH_CAPTURE_DISABLED: &str = "Graph-Capture ist nicht aktiviert";

pub(crate) const PERSISTENT_DISABLED: &str = "Persistent-Modus ist nicht aktiviert";
