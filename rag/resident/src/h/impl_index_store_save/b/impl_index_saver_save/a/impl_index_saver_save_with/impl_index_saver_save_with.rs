use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
use crate::c::save_config::SaveConfig;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
use crate::e::snapshot_source::SnapshotSource;
use crate::a::snapshot_token::SnapshotToken;
use crate::h::impl_index_store_save::a::save_error::SaveError::Unavailable;
use crate::a::save_outcome::SaveOutcome::Unchanged;
use crate::a::save_outcome::SaveOutcome::Written;
use std::clone::Clone;
use std::io::Result as IoResult;
use std::ops::Fn;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::PoisonError;
use tracing::debug;
use tracing::error;
use tracing::info;

impl IndexSaver {
    pub(crate) fn save_with(
        &self,
        sync_dir: &dyn Fn(&Path) -> IoResult<()>,
    ) -> Result<SaveOutcome, SaveError> {
        let _serial = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(snapshot) = self.source.snapshot() else {
            debug!(
                path = % self.config.path.display(), "index unchanged, nothing written"
            );
            return Ok(Unchanged);
        };
        match self.persist(&snapshot, sync_dir) {
            Ok(outcome) => {
                self.source.mark_saved(snapshot.token);
                if let Written { rows, row_groups } = outcome {
                    let header = &self.config.header;
                    info!(
                        path = % self.config.path.display(), schema_version = header
                        .schema_version, model_id = % header.model_id, model_revision = %
                        header.model_revision, rows, row_groups, "index saved"
                    );
                }
                Ok(outcome)
            }
            Err(cause) => {
                error!(
                    path = % self.config.path.display(), % cause, "index save failed"
                );
                Err(Unavailable {
                    path: self.config.path.clone(),
                    cause,
                })
            }
        }
    }
}
