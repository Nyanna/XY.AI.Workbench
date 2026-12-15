use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
use crate::l::inner_state::InnerState;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::n::impl_gpu_manager_write_back::a::mirror_report::MirrorReport;
use crate::a::payload_ref::PayloadRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::c::entry_ref_fn::entry_ref;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::e::gpu_manager_error::GpuManagerError::IndexWrite;
use crate::e::gpu_manager_error::GpuManagerError::InvalidVector;

impl GpuManager {
    /// Writes processed results into the index and registers them as resident.
    pub(crate) fn write_back(
        &self,
        items: &[MirrorItem],
    ) -> Result<MirrorReport, GpuManagerError> {
        let inner = &*self.inner;
        let index = inner.index()?;
        let writer = {
            let mut slot = lock(&inner.writer);
            Arc::clone(
                slot
                    .get_or_insert_with(|| Arc::new(
                        IndexWriter::new(Arc::clone(&index)),
                    )),
            )
        };
        let updates = inner.services.updates();
        let mut report = MirrorReport::default();
        for item in items {
            if item.vector.len() % inner.row_bytes != 0 {
                report
                    .failed
                    .push((
                        item.id,
                        InvalidVector {
                            len: item.vector.len(),
                            row_bytes: inner.row_bytes,
                        },
                    ));
                continue;
            }
            let payload = PayloadRef {
                vector: &item.vector,
                meta: &item.meta,
            };
            let identity = match writer.write(item.id, payload) {
                Ok(identity) => identity,
                Err(e) => {
                    report.failed.push((item.id, IndexWrite(e)));
                    continue;
                }
            };
            report.written.push((item.id, identity.stamp));
            match item.placed {
                Some(slot) => {
                    let previous = lock(inner.services.residency()).get(item.id);
                    if let Some(previous) = previous {
                        if previous.slot != slot {
                            inner.retire(previous.slot, item.id);
                        }
                    }
                    updates.push_bind(entry_ref(item.id), slot, identity.stamp);
                }
                None => {
                    lock(inner.services.residency())
                        .set_known_stamp(item.id, identity.stamp);
                }
            }
        }
        Ok(report)
    }
}
