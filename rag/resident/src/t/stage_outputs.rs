use crate::a::lib_tensor::LibTensor;
use crate::b::exec_batch::ExecBatch;
use crate::t::copy_rows_to_device::copy_rows_to_device;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::ordered_rows::ordered_rows;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::staged_outputs::StagedOutputs;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

/// Enqueues, after the pooling of `groups`, the copy of the rows of every task that keeps its
/// output on the device into a workspace region of its own. Without a workspace every task
/// materializes.
pub(crate) fn stage_outputs(
    workspace: Option<&GpuWorkspace>,
    batch: &ExecBatch<ResidentStep>,
    groups: &[(Vec<u32>, LibTensor)],
    dim: usize,
) -> Result<StagedOutputs, String> {
    let none = || StagedOutputs { regions: vec![None; batch.tasks.len()], ordered: None };
    let Some(workspace) = workspace else {
        return Ok(none());
    };
    if batch.tasks.iter().all(|step| step.step.node.materialize()) {
        return Ok(none());
    }
    let total = batch.spans.iter().map(|span| span.rows).sum();
    let ordered = ordered_rows(groups, total)?;
    let mut regions: Vec<Option<_>> = Vec::with_capacity(batch.tasks.len());
    for (step, span) in batch.tasks.iter().zip(&batch.spans) {
        if step.step.node.materialize() {
            regions.push(None);
            continue;
        }
        let staged = workspace.allocate_rows(span.rows, dim).and_then(|handle| {
            match copy_rows_to_device(&ordered, span.first_row, span.rows, workspace.base + handle.offset()) {
                Ok(()) => Ok(handle),
                Err(e) => {
                    workspace.release(handle);
                    Err(e)
                }
            }
        });
        match staged {
            Ok(handle) => regions.push(Some(handle)),
            Err(e) => {
                for handle in regions.into_iter().flatten() {
                    workspace.release(handle);
                }
                return Err(e);
            }
        }
    }
    Ok(StagedOutputs { regions, ordered: Some(ordered) })
}
